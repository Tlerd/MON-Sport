mod common;
mod oauth_world;

use axum::http::StatusCode;
use common::{DB_LOCK, TestResult, at};
use monsport_api::modules::oauth::connections::{OAuthContext, authenticate};
use monsport_api::shared::access_token::AccessTokenScope;
use monsport_api::shared::booking::Role;
use oauth_world::{CLIENT, RESOURCE, Raw, START, World, form, raw, sha, verifier, world};
use serde_json::{Value, json};

const NO_CONNECTION: &str = "Không tìm thấy kết nối";

fn grant_error(reply: &Raw, error: &str) {
    assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{}", reply.text);
    assert_eq!(reply.json(), json!({ "error": error }));
    assert_eq!(reply.header("cache-control"), "no-store");
    assert_eq!(reply.header("pragma"), "no-cache");
}

fn field<'a>(tokens: &'a Value, name: &str) -> TestResult<&'a str> {
    tokens[name].as_str().ok_or_else(|| "missing field".into())
}

async fn connections(w: &World) -> TestResult<i64> {
    w.h.count(r#"SELECT COUNT(*) FROM "OAuthConnection""#).await
}

async fn revoked(w: &World) -> TestResult<i64> {
    w.h.count(r#"SELECT COUNT(*) FROM "OAuthConnection" WHERE "revokedAt" IS NOT NULL"#)
        .await
}

async fn context(w: &World, token: &str) -> TestResult<Option<OAuthContext>> {
    authenticate(&w.h.pool, w.h.clock.as_ref(), token)
        .await
        .map_err(|err| format!("{err:?}").into())
}

#[tokio::test]
async fn ac_8_a_code_gives_tokens_and_the_rows_hold_only_hashes() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let code = w.code(w.an, &[], &["read", "book"]).await?;
    let reply = w.exchange(&code, &[]).await?;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    assert_eq!(reply.header("cache-control"), "no-store");
    assert_eq!(reply.header("pragma"), "no-cache");
    let tokens = reply.json();
    let access = field(&tokens, "access_token")?;
    let refresh = field(&tokens, "refresh_token")?;
    assert!(access.starts_with("mot_") && access.len() == 47);
    assert!(refresh.starts_with("mor_") && refresh.len() == 47);
    assert_eq!(tokens["token_type"], "Bearer");
    assert_eq!(tokens["expires_in"], 3600);
    assert_eq!(tokens["scope"], "read book offline_access");
    let row: (String, String, String, String, String, i64, i64) = sqlx::query_as(
        r#"SELECT "userId"::text, "clientId", scope::text, "accessTokenHash", "refreshTokenHash",
                  (EXTRACT(EPOCH FROM "accessExpiresAt" - "createdAt") * 1000)::bigint,
                  (EXTRACT(EPOCH FROM "refreshExpiresAt" - "createdAt") * 1000)::bigint
           FROM "OAuthConnection""#,
    )
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row.0, w.an.to_string());
    assert_eq!(row.1, CLIENT);
    assert_eq!(row.2, "BOOK");
    assert_eq!(row.3, sha(access));
    assert_eq!(row.4, sha(refresh));
    assert_eq!(row.5, 3_600_000);
    assert_eq!(row.6, 30 * 86_400_000);
    let used = w
        .h
        .count(r#"SELECT COUNT(*) FROM "OAuthRequest" WHERE "codeUsedAt" IS NOT NULL AND "connectionId" IS NOT NULL"#)
        .await?;
    assert_eq!(used, 1);

    let online = w
        .code(w.an, &[("scope", Some("read book"))], &["read"])
        .await?;
    let reply = w.exchange(&online, &[]).await?;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    assert_eq!(reply.json()["scope"], "read");
    assert!(reply.json().get("refresh_token").is_none());
    Ok(())
}

#[tokio::test]
async fn ac_9_bad_exchanges_are_refused_and_do_not_use_the_code() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let code = w.code(w.an, &[], &["read"]).await?;
    let wrong = "w".repeat(43);
    let long_code = "c".repeat(101);
    for (name, value) in [
        ("code_verifier", wrong.as_str()),
        ("code_verifier", "short"),
        ("code", "unknown"),
        ("code", long_code.as_str()),
        ("redirect_uri", "https://claude.ai/other"),
        ("client_id", "https://claude.ai/other"),
        ("resource", "https://la.example/api/mcp"),
    ] {
        grant_error(&w.exchange(&code, &[(name, value)]).await?, "invalid_grant");
    }
    for name in [
        "code",
        "redirect_uri",
        "client_id",
        "code_verifier",
        "resource",
    ] {
        grant_error(&w.exchange(&code, &[(name, "")]).await?, "invalid_request");
    }
    let verifier = verifier();
    let good = form(&[
        ("grant_type", "authorization_code"),
        ("code", &code),
        ("redirect_uri", oauth_world::CALLBACK),
        ("client_id", CLIENT),
        ("code_verifier", &verifier),
        ("resource", RESOURCE),
    ]);
    for extra in [
        format!("&code={code}"),
        "&x=1&x=2".to_owned(),
        "&code[]=1".to_owned(),
        "&a%5Bb%5D=1".to_owned(),
    ] {
        grant_error(
            &w.token_body(format!("{good}{extra}")).await?,
            "invalid_request",
        );
    }
    let as_json = raw(
        w.h.app.clone(),
        "POST",
        "/api/oauth/token",
        &[("content-type", "application/json")],
        Some(json!({ "grant_type": "authorization_code", "code": code }).to_string()),
    )
    .await?;
    grant_error(&as_json, "invalid_request");
    let bare = raw(w.h.app.clone(), "POST", "/api/oauth/token", &[], None).await?;
    grant_error(&bare, "invalid_request");
    grant_error(&w.token_body(String::new()).await?, "invalid_request");
    grant_error(
        &w.token(&[("grant_type", "password")]).await?,
        "unsupported_grant_type",
    );
    grant_error(
        &w.token(&[("grant_type", "")]).await?,
        "unsupported_grant_type",
    );

    let latin = raw(
        w.h.app.clone(),
        "POST",
        "/api/oauth/token",
        &[(
            "content-type",
            "application/x-www-form-urlencoded; charset=koi8-r",
        )],
        Some(good.clone()),
    )
    .await?;
    assert_eq!(latin.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let many = w.token_body(format!("{good}{}", "&".repeat(1000))).await?;
    assert_eq!(many.status, StatusCode::PAYLOAD_TOO_LARGE);
    let huge = w.token_body("a=".to_owned() + &"x".repeat(102_400)).await?;
    assert_eq!(huge.status, StatusCode::PAYLOAD_TOO_LARGE);

    assert_eq!(connections(&w).await?, 0);
    assert_eq!(w.token_body(good).await?.status, StatusCode::OK);
    grant_error(
        &w.exchange(&code, &[("code_verifier", wrong.as_str())])
            .await?,
        "invalid_grant",
    );
    assert_eq!(revoked(&w).await?, 0);
    grant_error(&w.exchange(&code, &[]).await?, "invalid_grant");
    assert_eq!(connections(&w).await?, 1);
    assert_eq!(revoked(&w).await?, 1);

    let late = w.code(w.an, &[], &["read"]).await?;
    w.h.clock.set(at("2026-12-01T03:01:00Z")?);
    grant_error(&w.exchange(&late, &[]).await?, "invalid_grant");
    Ok(())
}

#[tokio::test]
async fn ac_9_two_exchanges_of_one_code_give_one_connection() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let code = w.code(w.an, &[], &["read"]).await?;
    let (a, b) = tokio::join!(w.exchange(&code, &[]), w.exchange(&code, &[]));
    let (a, b) = (a?, b?);
    let mut statuses = [a.status.as_u16(), b.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 400]);
    assert_eq!(connections(&w).await?, 1);
    Ok(())
}

#[tokio::test]
async fn ac_12_refresh_rotates_and_a_reuse_after_60_seconds_revokes() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let first = w.connect(w.an).await?;
    let old = field(&first, "refresh_token")?;
    grant_error(
        &w.refresh(old, &[("client_id", "https://claude.ai/other")])
            .await?,
        "invalid_grant",
    );
    grant_error(
        &w.refresh(old, &[("resource", "https://la.example/api/mcp")])
            .await?,
        "invalid_target",
    );
    grant_error(
        &w.refresh(old, &[("resource", "")]).await?,
        "invalid_target",
    );
    grant_error(
        &w.refresh(old, &[("client_id", "")]).await?,
        "invalid_request",
    );
    grant_error(&w.refresh(&"r".repeat(101), &[]).await?, "invalid_grant");

    w.h.clock.set(at("2026-12-01T03:59:00Z")?);
    let reply = w.refresh(old, &[]).await?;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    assert_eq!(reply.header("cache-control"), "no-store");
    let next = reply.json();
    assert_eq!(next["scope"], "read book offline_access");
    let new_access = field(&next, "access_token")?;
    let new_refresh = field(&next, "refresh_token")?;
    assert_ne!(new_refresh, old);
    let row: (String, String, String) = sqlx::query_as(
        r#"SELECT "accessTokenHash", "refreshTokenHash", "previousRefreshTokenHash" FROM "OAuthConnection""#,
    )
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(row, (sha(new_access), sha(new_refresh), sha(old)));
    assert!(context(&w, field(&first, "access_token")?).await?.is_none());

    w.h.clock.set(at("2026-12-01T03:59:59Z")?);
    grant_error(&w.refresh(old, &[]).await?, "invalid_grant");
    assert_eq!(revoked(&w).await?, 0);
    assert!(context(&w, new_access).await?.is_some());

    w.h.clock.set(at("2026-12-01T04:00:00Z")?);
    grant_error(&w.refresh(old, &[]).await?, "invalid_grant");
    assert_eq!(revoked(&w).await?, 1);
    assert!(context(&w, new_access).await?.is_none());
    grant_error(&w.refresh(new_refresh, &[]).await?, "invalid_grant");
    Ok(())
}

#[tokio::test]
async fn ac_12_two_refreshes_of_one_token_give_one_new_pair() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let first = w.connect(w.an).await?;
    let old = field(&first, "refresh_token")?;
    let (a, b) = tokio::join!(w.refresh(old, &[]), w.refresh(old, &[]));
    let (a, b) = (a?, b?);
    let mut statuses = [a.status.as_u16(), b.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 400]);
    assert_eq!(revoked(&w).await?, 0);
    Ok(())
}

#[tokio::test]
async fn ac_12_idle_refresh_and_the_90_day_limit_end_a_connection() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let idle = w.connect(w.an).await?;
    w.h.clock.set(at("2027-01-01T03:00:00Z")?);
    grant_error(
        &w.refresh(field(&idle, "refresh_token")?, &[]).await?,
        "invalid_grant",
    );

    w.h.clock.set(at(START)?);
    let mut current = field(&w.connect(w.an).await?, "refresh_token")?.to_owned();
    for day in ["2026-12-26", "2027-01-20", "2027-02-14"] {
        w.h.clock.set(at(&format!("{day}T03:00:00Z"))?);
        let reply = w.refresh(&current, &[]).await?;
        assert_eq!(reply.status, StatusCode::OK, "{day} {}", reply.text);
        current = field(&reply.json(), "refresh_token")?.to_owned();
    }
    w.h.clock.set(at("2027-03-02T03:00:00Z")?);
    grant_error(&w.refresh(&current, &[]).await?, "invalid_grant");
    Ok(())
}

#[tokio::test]
async fn ac_13_lock_unlock_and_old_approvals_end_access() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let tokens = w.connect(w.an).await?;
    let code = w.hand_request(w.an, START).await?;
    sqlx::query(r#"UPDATE "User" SET "sessionsValidFrom" = $2::text::timestamptz WHERE id = $1::text::uuid"#)
        .bind(w.an.to_string())
        .bind("2026-12-01T03:00:20Z")
        .execute(&w.h.pool)
        .await?;
    w.h.clock.set(at("2026-12-01T03:00:30Z")?);
    grant_error(&w.exchange(&code, &[]).await?, "invalid_grant");
    assert!(
        context(&w, field(&tokens, "access_token")?)
            .await?
            .is_none()
    );
    grant_error(
        &w.refresh(field(&tokens, "refresh_token")?, &[]).await?,
        "invalid_grant",
    );
    assert_eq!(connections(&w).await?, 1);
    let kept: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM "OAuthRequest" WHERE "codeHash" = $1 AND "codeUsedAt" IS NULL"#,
    )
    .bind(sha(&code))
    .fetch_one(&w.h.pool)
    .await?;
    assert_eq!(kept, 1);

    let locked = w.hand_request(w.bao, "2026-12-01T03:00:30Z").await?;
    sqlx::query(r#"UPDATE "User" SET "lockedAt" = now() WHERE id = $1::text::uuid"#)
        .bind(w.bao.to_string())
        .execute(&w.h.pool)
        .await?;
    grant_error(&w.exchange(&locked, &[]).await?, "invalid_grant");
    assert_eq!(connections(&w).await?, 1);
    Ok(())
}

async fn last_used(w: &World) -> TestResult<i64> {
    w.h.count(r#"SELECT (EXTRACT(EPOCH FROM "lastUsedAt") * 1000)::bigint FROM "OAuthConnection""#)
        .await
}

#[tokio::test]
async fn ac_13_authenticate_reads_only_a_live_access_token() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let tokens = w.connect(w.an).await?;
    let access = field(&tokens, "access_token")?;
    let seen = context(&w, access).await?.ok_or("no context")?;
    assert_eq!(
        (seen.user_id, seen.role, seen.scope),
        (w.an, Role::User, AccessTokenScope::Book)
    );
    let start = common::ms_of(at(START)?)?;
    assert_eq!(last_used(&w).await?, start);
    w.h.clock.set(at("2026-12-01T03:01:00Z")?);
    context(&w, access).await?;
    assert_eq!(last_used(&w).await?, start);
    w.h.clock.set(at("2026-12-01T03:01:01Z")?);
    context(&w, access).await?;
    assert_eq!(last_used(&w).await?, start + 61_000);

    let unknown = format!("mot_{}", "x".repeat(43));
    let long = format!("mot_{}", "x".repeat(200));
    for bad in [
        unknown.as_str(),
        long.as_str(),
        field(&tokens, "refresh_token")?,
        "mst_x",
    ] {
        assert!(context(&w, bad).await?.is_none(), "{bad}");
    }
    w.h.clock.set(at("2026-12-01T04:00:00Z")?);
    assert!(context(&w, access).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn ac_14_an_exchange_never_makes_an_11th_connection() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for _ in 0..9 {
        w.seed_connection(w.an, START).await?;
    }
    let one = w.hand_request(w.an, START).await?;
    let two = w.hand_request(w.an, START).await?;
    let (a, b) = tokio::join!(w.exchange(&one, &[]), w.exchange(&two, &[]));
    let mut statuses = [a?.status.as_u16(), b?.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 400]);
    assert_eq!(connections(&w).await?, 10);
    Ok(())
}

#[tokio::test]
async fn ac_15_the_61st_token_request_in_a_minute_gives_429() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    for _ in 0..60 {
        assert_eq!(
            w.token(&[("grant_type", "password")]).await?.status,
            StatusCode::BAD_REQUEST
        );
    }
    let reply = w.token(&[("grant_type", "password")]).await?;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        reply.json(),
        json!({ "message": "Quá nhiều lệnh. Thử lại sau" })
    );
    let key: String = sqlx::query_scalar(r#"SELECT key FROM "AuthThrottle""#)
        .fetch_one(&w.h.pool)
        .await?;
    assert!(key.starts_with("oauth-token-ip:"));
    Ok(())
}

#[tokio::test]
async fn ac_19_list_and_revoke_only_the_callers_valid_connections() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let older = w.seed_connection(w.an, "2026-11-30T03:00:00Z").await?;
    sqlx::query(r#"UPDATE "OAuthConnection" SET "accessExpiresAt" = $1::text::timestamptz"#)
        .bind("2026-12-01T04:00:00Z")
        .execute(&w.h.pool)
        .await?;
    let newer = w.seed_connection(w.an, START).await?;
    let gone = w.seed_connection(w.an, "2026-09-01T00:00:00Z").await?;
    let other = w.seed_connection(w.bao, START).await?;
    let path = "/api/me/oauth-connections";
    let list = w.h.call("GET", path, Some(w.an), None).await?;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(
        list.body,
        json!({ "connections": [
            { "id": newer, "clientName": "Claude", "scope": "READ", "createdAt": "2026-12-01T03:00:00.000Z", "lastUsedAt": null },
            { "id": older, "clientName": "Claude", "scope": "READ", "createdAt": "2026-11-30T03:00:00.000Z", "lastUsedAt": null },
        ] })
    );
    for id in [other.to_string(), gone.to_string(), "not-a-uuid".to_owned()] {
        let reply =
            w.h.call("DELETE", &format!("{path}/{id}"), Some(w.an), None)
                .await?;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{id}");
        assert_eq!(common::message(&reply), NO_CONNECTION);
    }
    assert_eq!(revoked(&w).await?, 0);
    let done =
        w.h.call("DELETE", &format!("{path}/{newer}"), Some(w.an), None)
            .await?;
    assert_eq!(done.status, StatusCode::NO_CONTENT);
    let again =
        w.h.call("DELETE", &format!("{path}/{newer}"), Some(w.an), None)
            .await?;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
    assert_eq!(
        w.h.call("GET", path, Some(w.binh), None).await?.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        w.h.call("GET", path, None, None).await?.status,
        StatusCode::UNAUTHORIZED
    );
    let guest =
        w.h.call("DELETE", &format!("{path}/{older}"), None, None)
            .await?;
    assert_eq!(guest.status, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn ac_6_reused_code_with_matching_verifier_revokes_connection() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let code = w.code(w.an, &[], &["read", "book"]).await?;
    let reply = w.exchange(&code, &[]).await?;
    assert_eq!(reply.status, StatusCode::OK);
    let tokens = reply.json();
    let access = field(&tokens, "access_token")?;
    let refresh = field(&tokens, "refresh_token")?;
    assert!(context(&w, access).await?.is_some());

    let wrong = "w".repeat(43);
    grant_error(
        &w.exchange(&code, &[("code_verifier", wrong.as_str())])
            .await?,
        "invalid_grant",
    );
    assert_eq!(revoked(&w).await?, 0);
    assert!(context(&w, access).await?.is_some());

    w.h.clock.set(at("2026-12-01T03:05:00Z")?);
    grant_error(&w.exchange(&code, &[]).await?, "invalid_grant");
    assert_eq!(revoked(&w).await?, 1);
    assert!(context(&w, access).await?.is_none());
    grant_error(&w.refresh(refresh, &[]).await?, "invalid_grant");
    Ok(())
}

#[tokio::test]
async fn ac_7_older_rotated_refresh_token_reuse_after_grace_revokes_connection() -> TestResult {
    let _guard = DB_LOCK.lock().await;
    let w = world().await?;
    let first = w.connect(w.an).await?;
    let r1 = field(&first, "refresh_token")?.to_owned();

    w.h.clock.set(at("2026-12-01T03:10:00Z")?);
    let second = w.refresh(&r1, &[]).await?;
    assert_eq!(second.status, StatusCode::OK);
    let r2 = field(&second.json(), "refresh_token")?.to_owned();

    w.h.clock.set(at("2026-12-01T03:10:30Z")?);
    let third = w.refresh(&r2, &[]).await?;
    assert_eq!(third.status, StatusCode::OK);
    let r3 = field(&third.json(), "refresh_token")?.to_owned();
    let a3 = field(&third.json(), "access_token")?.to_owned();

    let history: i64 =
        w.h.count(r#"SELECT COUNT(*) FROM "OAuthRefreshToken""#)
            .await?;
    assert_eq!(history, 2);

    w.h.clock.set(at("2026-12-01T03:10:59Z")?);
    grant_error(&w.refresh(&r1, &[]).await?, "invalid_grant");
    assert_eq!(revoked(&w).await?, 0);
    assert!(context(&w, &a3).await?.is_some());

    w.h.clock.set(at("2026-12-01T03:11:00Z")?);
    grant_error(&w.refresh(&r1, &[]).await?, "invalid_grant");
    assert_eq!(revoked(&w).await?, 1);
    assert!(context(&w, &a3).await?.is_none());
    grant_error(&w.refresh(&r3, &[]).await?, "invalid_grant");
    Ok(())
}
