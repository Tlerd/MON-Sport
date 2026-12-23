mod common;

use axum::http::StatusCode;
use common::{DB_LOCK, Harness, Reply, TestResult, at, message, send_owned, session_cookie};
use monsport_api::modules::access_tokens::service::{AccessTokenContext, authenticate, hash_token};
use monsport_api::modules::database::Clock;
use monsport_api::shared::access_token::AccessTokenScope;
use monsport_api::shared::booking::Role;
use serde_json::{Value, json};
use tokio::task::JoinSet;
use uuid::Uuid;

const START: &str = "2026-12-01T03:00:00Z";
const FULL: &str = "Bạn đã có 5 mã. Thu hồi một mã trước";

struct World {
    h: Harness,
    an: Uuid,
    bao: Uuid,
    binh: Uuid,
    staff: Uuid,
    admin: Uuid,
}

async fn world() -> TestResult<World> {
    let h = Harness::new(at(START)?).await?;
    let an = h.user("An", "0901234567", "USER", None).await?;
    let bao = h.user("Bảo", "0901234568", "USER", None).await?;
    let binh = h.user("Bình", "0912345678", "OWNER", None).await?;
    let admin = h.user("Quản trị", "0900000001", "ADMIN", None).await?;
    let venue = h.venue(binh, "Cầu lông A", "0281234567", 360, 1380).await?;
    let staff = h
        .user("Nhân viên", "0901234569", "STAFF", Some(venue))
        .await?;
    Ok(World {
        h,
        an,
        bao,
        binh,
        staff,
        admin,
    })
}

fn token_body() -> Value {
    json!({ "name": "Claude Code", "scope": "BOOK", "expiresInDays": 30 })
}

async fn create(w: &World, who: Option<Uuid>, body: Value) -> TestResult<Reply> {
    w.h.call("POST", "/api/me/access-tokens", who, Some(body))
        .await
}

async fn list(w: &World, who: Option<Uuid>) -> TestResult<Reply> {
    w.h.call("GET", "/api/me/access-tokens", who, None).await
}

async fn revoke(w: &World, who: Option<Uuid>, id: &str) -> TestResult<Reply> {
    w.h.call("DELETE", &format!("/api/me/access-tokens/{id}"), who, None)
        .await
}

async fn auth(w: &World, secret: &str) -> TestResult<Option<AccessTokenContext>> {
    authenticate(&w.h.pool, w.h.clock.as_ref(), secret)
        .await
        .map_err(|err| format!("{err:?}").into())
}

async fn seed_token(
    w: &World,
    user_id: Uuid,
    created_at: &str,
    expires_at: &str,
    revoked_at: Option<&str>,
) -> TestResult<Uuid> {
    let id = Uuid::now_v7();
    let hash = hash_token(&format!("mst_seed_{id}"));
    sqlx::query(
        r#"INSERT INTO "AccessToken" (id, "userId", name, scope, prefix, "tokenHash", "createdAt", "expiresAt", "revokedAt")
           VALUES ($1::text::uuid, $2::text::uuid, 'seed', 'READ'::"AccessTokenScope", 'mst_seed0000', $3,
                   $4::timestamptz, $5::timestamptz, $6::timestamptz)"#,
    )
    .bind(id.to_string())
    .bind(user_id.to_string())
    .bind(hash)
    .bind(created_at)
    .bind(expires_at)
    .bind(revoked_at)
    .execute(&w.h.pool)
    .await?;
    Ok(id)
}

#[tokio::test]
async fn ac_2_creates_token_with_201_secret_once_and_sha256_hash_only() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let res = create(&w, Some(w.an), token_body()).await?;
    assert_eq!(res.status, StatusCode::CREATED);
    assert_eq!(res.cache_control.as_deref(), Some("no-store"));
    let secret = res.body["secret"].as_str().ok_or("secret")?;
    assert!(secret.starts_with("mst_"));
    assert_eq!(secret.len(), 47);
    assert!(
        secret[4..]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    );
    let token = &res.body["token"];
    assert_eq!(token["createdAt"], "2026-12-01T03:00:00.000Z");
    assert_eq!(token["expiresAt"], "2026-12-31T03:00:00.000Z");
    assert_eq!(token["prefix"], &secret[..12]);
    assert_eq!(token["lastUsedAt"], Value::Null);

    let stored_hash: String =
        sqlx::query_scalar(r#"SELECT "tokenHash" FROM "AccessToken" WHERE id = $1::text::uuid"#)
            .bind(token["id"].as_str().ok_or("id")?)
            .fetch_one(&w.h.pool)
            .await?;
    assert_eq!(stored_hash, hash_token(secret));

    let got = list(&w, Some(w.an)).await?;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(got.body["tokens"], json!([token]));
    let text = got.body.to_string();
    assert!(!text.contains("secret"));
    assert!(!text.contains("tokenHash"));

    for bad in [
        json!({ "name": "   ", "scope": "BOOK", "expiresInDays": 30 }),
        json!({ "name": "ok", "scope": "ADMIN", "expiresInDays": 30 }),
        json!({ "name": "ok", "scope": "BOOK", "expiresInDays": 60 }),
        json!({ "name": "ok", "scope": "BOOK", "expiresInDays": 30, "extra": 1 }),
    ] {
        let invalid = create(&w, Some(w.an), bad).await?;
        assert_eq!(invalid.status, StatusCode::BAD_REQUEST);
        assert_eq!(message(&invalid), "Dữ liệu không hợp lệ");
    }
    Ok(())
}

#[tokio::test]
async fn ac_3_sixth_valid_token_gets_409_and_revoked_expired_pre_unlock_ignored() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for _ in 0..5 {
        seed_token(&w, w.an, START, "2026-12-31T03:00:00Z", None).await?;
    }
    seed_token(&w, w.an, START, "2026-12-31T03:00:00Z", Some(START)).await?;
    seed_token(
        &w,
        w.an,
        "2026-11-01T00:00:00Z",
        "2026-11-30T00:00:00Z",
        None,
    )
    .await?;
    seed_token(
        &w,
        w.an,
        "2026-11-30T00:00:00Z",
        "2026-12-31T03:00:00Z",
        None,
    )
    .await?;
    sqlx::query(
        r#"UPDATE "User" SET "sessionsValidFrom" = $2::timestamptz WHERE id = $1::text::uuid"#,
    )
    .bind(w.an.to_string())
    .bind("2026-11-30T12:00:00Z")
    .execute(&w.h.pool)
    .await?;
    let before = w.h.count(r#"SELECT COUNT(*) FROM "AccessToken""#).await?;

    let res = create(&w, Some(w.an), token_body()).await?;
    assert_eq!(res.status, StatusCode::CONFLICT);
    assert_eq!(message(&res), FULL);
    assert_eq!(
        w.h.count(r#"SELECT COUNT(*) FROM "AccessToken""#).await?,
        before
    );
    let got = list(&w, Some(w.an)).await?;
    assert_eq!(got.status, StatusCode::OK);
    assert_eq!(got.body["tokens"].as_array().map(Vec::len), Some(5));
    Ok(())
}

#[tokio::test]
async fn ac_3_two_parallel_posts_at_4_tokens_give_201_and_409() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for _ in 0..4 {
        seed_token(&w, w.an, START, "2026-12-31T03:00:00Z", None).await?;
    }
    let cookie = session_cookie(w.an, w.h.clock.now())?;
    let mut tasks = JoinSet::new();
    for _ in 0..2 {
        tasks.spawn(send_owned(
            w.h.app.clone(),
            "POST",
            "/api/me/access-tokens".to_owned(),
            Some(cookie.clone()),
            Some(token_body()),
        ));
    }
    let mut statuses = Vec::new();
    while let Some(joined) = tasks.join_next().await {
        statuses.push(joined??.status.as_u16());
    }
    statuses.sort_unstable();
    assert_eq!(statuses, [201, 409]);
    let got = list(&w, Some(w.an)).await?;
    assert_eq!(got.body["tokens"].as_array().map(Vec::len), Some(5));
    assert_eq!(w.h.count(r#"SELECT COUNT(*) FROM "AccessToken""#).await?, 5);
    Ok(())
}

#[tokio::test]
async fn ac_3_owner_staff_admin_get_403_and_guest_gets_401() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for who in [w.binh, w.staff, w.admin] {
        let res = create(&w, Some(who), token_body()).await?;
        assert_eq!(res.status, StatusCode::FORBIDDEN);
        assert_eq!(message(&res), "Bạn không có quyền làm việc này");
        assert_eq!(list(&w, Some(who)).await?.status, StatusCode::FORBIDDEN);
    }
    assert_eq!(
        create(&w, None, token_body()).await?.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(list(&w, None).await?.status, StatusCode::UNAUTHORIZED);
    assert_eq!(w.h.count(r#"SELECT COUNT(*) FROM "AccessToken""#).await?, 0);
    Ok(())
}

#[tokio::test]
async fn ac_4_revokes_own_token_with_204_and_refuses_other_or_bad_id() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let m1 = create(&w, Some(w.an), token_body()).await?;
    let m2 = create(&w, Some(w.bao), token_body()).await?;
    let m1_id = m1.body["token"]["id"].as_str().ok_or("m1 id")?;
    let m2_id = m2.body["token"]["id"].as_str().ok_or("m2 id")?;
    let m1_secret = m1.body["secret"].as_str().ok_or("m1 secret")?;
    let m2_secret = m2.body["secret"].as_str().ok_or("m2 secret")?;

    let del = revoke(&w, Some(w.an), m1_id).await?;
    assert_eq!(del.status, StatusCode::NO_CONTENT);
    let got = list(&w, Some(w.an)).await?;
    assert_eq!(got.body["tokens"], json!([]));
    assert!(auth(&w, m1_secret).await?.is_none());

    let other = revoke(&w, Some(w.an), m2_id).await?;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    assert_eq!(message(&other), "Không tìm thấy mã");
    assert!(auth(&w, m2_secret).await?.is_some());
    assert_eq!(
        revoke(&w, Some(w.an), "abc").await?.status,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[tokio::test]
async fn ac_7_lock_and_unlock_revoke_old_token_and_new_token_works() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let old = create(&w, Some(w.an), token_body()).await?;
    let old_secret = old.body["secret"].as_str().ok_or("old secret")?;
    w.h.clock.set(at("2026-12-01T04:00:00Z")?);
    let lock =
        w.h.call(
            "POST",
            &format!("/api/admin/users/{}/lock", w.an),
            Some(w.admin),
            None,
        )
        .await?;
    assert_eq!(lock.status, StatusCode::OK);
    let unlock =
        w.h.call(
            "POST",
            &format!("/api/admin/users/{}/unlock", w.an),
            Some(w.admin),
            None,
        )
        .await?;
    assert_eq!(unlock.status, StatusCode::OK);

    w.h.clock.set(at("2026-12-01T05:00:00Z")?);
    assert!(auth(&w, old_secret).await?.is_none());
    let fresh = create(&w, Some(w.an), token_body()).await?;
    let fresh_secret = fresh.body["secret"].as_str().ok_or("fresh secret")?;
    let ctx = auth(&w, fresh_secret)
        .await?
        .ok_or("expected valid context")?;
    assert_eq!(ctx.user_id, w.an);
    assert_eq!(ctx.role, Role::User);
    assert_eq!(ctx.scope, AccessTokenScope::Book);
    Ok(())
}

#[tokio::test]
async fn ac_7_wrong_secret_expired_token_and_last_used_at_throttle() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let made = create(&w, Some(w.an), token_body()).await?;
    let id = made.body["token"]["id"].as_str().ok_or("id")?;
    let secret = made.body["secret"].as_str().ok_or("secret")?;

    assert!(auth(&w, "mst_wrong").await?.is_none());

    w.h.clock.set(at("2026-12-01T03:10:00Z")?);
    assert!(auth(&w, secret).await?.is_some());
    let first_used: Option<i64> = sqlx::query_scalar(
        r#"SELECT (EXTRACT(EPOCH FROM "lastUsedAt") * 1000)::bigint FROM "AccessToken" WHERE id = $1::text::uuid"#,
    )
    .bind(id)
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(
        first_used,
        Some(common::ms_of(at("2026-12-01T03:10:00Z")?)?)
    );

    w.h.clock.set(at("2026-12-01T03:11:00Z")?);
    assert!(auth(&w, secret).await?.is_some());
    let at_60s: Option<i64> = sqlx::query_scalar(
        r#"SELECT (EXTRACT(EPOCH FROM "lastUsedAt") * 1000)::bigint FROM "AccessToken" WHERE id = $1::text::uuid"#,
    )
    .bind(id)
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(at_60s, first_used);

    w.h.clock.set(at("2026-12-01T03:11:00.001Z")?);
    assert!(auth(&w, secret).await?.is_some());
    let after_60s: Option<i64> = sqlx::query_scalar(
        r#"SELECT (EXTRACT(EPOCH FROM "lastUsedAt") * 1000)::bigint FROM "AccessToken" WHERE id = $1::text::uuid"#,
    )
    .bind(id)
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(
        after_60s,
        Some(common::ms_of(at("2026-12-01T03:11:00.001Z")?)?)
    );

    w.h.clock.set(at("2026-12-31T03:00:00Z")?);
    assert!(auth(&w, secret).await?.is_none());

    w.h.clock.set(at(START)?);
    sqlx::query(r#"UPDATE "User" SET "lockedAt" = $2::timestamptz WHERE id = $1::text::uuid"#)
        .bind(w.an.to_string())
        .bind(START)
        .execute(&w.h.pool)
        .await?;
    assert!(auth(&w, secret).await?.is_none());

    sqlx::query(
        r#"UPDATE "User" SET "lockedAt" = NULL, "deletedAt" = $2::timestamptz WHERE id = $1::text::uuid"#,
    )
    .bind(w.an.to_string())
    .bind(START)
    .execute(&w.h.pool)
    .await?;
    assert!(auth(&w, secret).await?.is_none());
    Ok(())
}
