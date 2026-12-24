use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use monsport_api::app::{AppState, build_router_with_static};
use monsport_api::modules::database::{SystemClock, health_pool, main_pool};
use monsport_api::serve_web::StaticDirs;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult<T = ()> = Result<T, Box<dyn Error + Send + Sync>>;

const DEAD_URL: &str = "postgresql://monsport:monsport@127.0.0.1:1/none";

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> TestResult<Self> {
        let path = std::env::temp_dir().join(format!("{prefix}-{}", Uuid::now_v7()));
        fs::create_dir_all(&path)?;
        Ok(Self { path })
    }

    fn write(&self, rel: &str, content: &str) -> TestResult<()> {
        let target = self.path.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(target, content)?;
        Ok(())
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct ResponseData {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

fn router_with(web: Option<&Path>, mobile: Option<&Path>) -> TestResult<Router> {
    let state = AppState::new(
        main_pool(DEAD_URL, 1)?,
        health_pool(DEAD_URL, 1)?,
        Arc::new(SystemClock),
    );
    Ok(build_router_with_static(
        state,
        StaticDirs {
            web_dist: web.map(Path::to_path_buf),
            mobile_dist: mobile.map(Path::to_path_buf),
        },
    ))
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    extra_headers: &[(&str, &str)],
) -> TestResult<ResponseData> {
    let mut builder = Request::builder().method(method).uri(uri);
    for &(name, value) in extra_headers {
        builder = builder.header(name, value);
    }
    let request = builder.body(Body::empty())?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await?.to_bytes();
    let body = String::from_utf8(bytes.to_vec())?;
    Ok(ResponseData {
        status,
        headers,
        body,
    })
}

fn hdr<'a>(res: &'a ResponseData, name: &str) -> Option<&'a str> {
    res.headers.get(name).and_then(|v| v.to_str().ok())
}

fn seed_web(dir: &TempDir) -> TestResult<()> {
    dir.write("index.html", "<!doctype html><div id=\"web-root\"></div>")?;
    dir.write("app.js", "console.log(1)")?;
    dir.write("sw.js", "self.addEventListener(\"fetch\", () => {});")?;
    dir.write("manifest.webmanifest", "{\"name\":\"MONSPORT\"}")?;
    dir.write("icon-192.png", "png")?;
    dir.write("assets/main-abc123.js", "console.log(\"web-asset\")")?;
    Ok(())
}

fn seed_mobile(dir: &TempDir) -> TestResult<()> {
    dir.write(
        "index.html",
        "<!doctype html><div id=\"mobile-root\"></div>",
    )?;
    dir.write("assets/main.js", "console.log(\"mobile\")")?;
    dir.write("assets/icon-def456.png", "png")?;
    dir.write(
        "_expo/static/js/web/entry-789.js",
        "console.log(\"expo-asset\")",
    )?;
    Ok(())
}

#[tokio::test]
async fn ac_17_mobile_app_is_served_under_app_prefix_with_redirect_and_spa_fallback() -> TestResult
{
    let web = TempDir::new("monsport-web")?;
    let mobile = TempDir::new("monsport-mobile")?;
    seed_web(&web)?;
    seed_mobile(&mobile)?;
    let app = router_with(Some(web.path()), Some(mobile.path()))?;

    let res_page = send(
        &app,
        Method::GET,
        "/app/lich-cua-toi",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(res_page.status, StatusCode::OK);
    assert!(res_page.body.contains("id=\"mobile-root\""));
    assert!(!res_page.body.contains("id=\"web-root\""));
    assert_eq!(hdr(&res_page, "cache-control"), Some("no-cache"));

    let res_slash = send(&app, Method::GET, "/app/", &[("accept", "text/html")]).await?;
    assert_eq!(res_slash.status, StatusCode::OK);
    assert!(res_slash.body.contains("id=\"mobile-root\""));
    assert_eq!(hdr(&res_slash, "cache-control"), Some("no-cache"));

    let res_redir = send(&app, Method::GET, "/app", &[]).await?;
    assert_eq!(res_redir.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(hdr(&res_redir, "location"), Some("/app/"));

    let res_redir_q = send(&app, Method::GET, "/app?from=line", &[]).await?;
    assert_eq!(res_redir_q.status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(hdr(&res_redir_q, "location"), Some("/app/?from=line"));

    let res_js = send(&app, Method::GET, "/app/assets/main.js", &[]).await?;
    assert_eq!(res_js.status, StatusCode::OK);
    assert_eq!(res_js.body, "console.log(\"mobile\")");

    let res_missing = send(&app, Method::GET, "/app/missing.js", &[]).await?;
    assert_eq!(res_missing.status, StatusCode::NOT_FOUND);

    let res_web = send(
        &app,
        Method::GET,
        "/lich-cua-toi",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(res_web.status, StatusCode::OK);
    assert!(res_web.body.contains("id=\"web-root\""));
    Ok(())
}

#[tokio::test]
async fn ac_19_without_mobile_dist_app_routes_fall_back_to_web_index() -> TestResult {
    let web = TempDir::new("monsport-web-only")?;
    seed_web(&web)?;
    let app = router_with(Some(web.path()), None)?;

    let res = send(&app, Method::GET, "/app/", &[("accept", "text/html")]).await?;
    assert_eq!(res.status, StatusCode::OK);
    assert!(res.body.contains("id=\"web-root\""));
    assert!(!res.body.contains("id=\"mobile-root\""));
    Ok(())
}

#[tokio::test]
async fn ac_20_ket_noi_ai_denies_framing_and_other_pages_allow_self_while_well_known_404s()
-> TestResult {
    let web = TempDir::new("monsport-frame")?;
    seed_web(&web)?;
    let app = router_with(Some(web.path()), None)?;

    for path in ["/ket-noi-ai", "/ket-noi-ai/", "/ket-noi-ai/cho-phep"] {
        let res = send(&app, Method::GET, path, &[("accept", "text/html")]).await?;
        assert_eq!(res.status, StatusCode::OK, "{path}");
        assert!(res.body.contains("id=\"web-root\""));
        let csp = hdr(&res, "content-security-policy").unwrap_or_default();
        assert!(csp.contains("frame-ancestors 'none'"), "{csp}");
        assert!(!csp.contains("frame-ancestors 'self'"), "{csp}");
        assert!(csp.contains("script-src 'self'"), "{csp}");
        assert_eq!(hdr(&res, "x-frame-options"), Some("DENY"));

        let etag = hdr(&res, "etag").ok_or("missing etag")?;
        let reval = send(
            &app,
            Method::GET,
            path,
            &[("accept", "text/html"), ("if-none-match", etag)],
        )
        .await?;
        assert_eq!(reval.status, StatusCode::NOT_MODIFIED);
        let reval_csp = hdr(&reval, "content-security-policy").unwrap_or_default();
        assert!(reval_csp.contains("frame-ancestors 'none'"));
        assert_eq!(hdr(&reval, "x-frame-options"), Some("DENY"));
    }

    let other = send(
        &app,
        Method::GET,
        "/chu-san/yeu-cau",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(other.status, StatusCode::OK);
    let csp = hdr(&other, "content-security-policy").unwrap_or_default();
    assert!(!csp.contains("frame-ancestors 'none'"));
    assert_eq!(hdr(&other, "x-frame-options"), Some("SAMEORIGIN"));

    let well_known = send(
        &app,
        Method::GET,
        "/.well-known/khong-co",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(well_known.status, StatusCode::NOT_FOUND);
    assert!(!well_known.body.contains("id=\"web-root\""));
    Ok(())
}

#[tokio::test]
async fn ac_21_web_spa_deep_links_static_files_head_and_api_boundaries() -> TestResult {
    let web = TempDir::new("monsport-spa")?;
    seed_web(&web)?;
    let app = router_with(Some(web.path()), None)?;

    let deep = send(
        &app,
        Method::GET,
        "/chu-san/yeu-cau",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(deep.status, StatusCode::OK);
    assert!(deep.body.contains("id=\"web-root\""));

    let file = send(&app, Method::GET, "/app.js", &[]).await?;
    assert_eq!(file.status, StatusCode::OK);
    assert_eq!(file.body, "console.log(1)");

    let api_ok = send(&app, Method::GET, "/api/auth/providers", &[]).await?;
    assert_eq!(api_ok.status, StatusCode::OK);

    let api_404 = send(
        &app,
        Method::GET,
        "/api/nothing",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(api_404.status, StatusCode::NOT_FOUND);
    assert!(!api_404.body.contains("id=\"web-root\""));

    let upper_api = send(&app, Method::GET, "/API/ping", &[("accept", "text/html")]).await?;
    assert_eq!(upper_api.status, StatusCode::NOT_FOUND);
    assert!(!upper_api.body.contains("id=\"web-root\""));

    let missing_js = send(&app, Method::GET, "/missing.js", &[("accept", "*/*")]).await?;
    assert_eq!(missing_js.status, StatusCode::NOT_FOUND);

    let json_accept = send(
        &app,
        Method::GET,
        "/chu-san/yeu-cau",
        &[("accept", "application/json")],
    )
    .await?;
    assert_eq!(json_accept.status, StatusCode::NOT_FOUND);
    assert!(!json_accept.body.contains("id=\"web-root\""));

    let post_page = send(
        &app,
        Method::POST,
        "/chu-san/yeu-cau",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(post_page.status, StatusCode::NOT_FOUND);

    let head = send(
        &app,
        Method::HEAD,
        "/chu-san/yeu-cau",
        &[("accept", "text/html")],
    )
    .await?;
    assert_eq!(head.status, StatusCode::OK);
    assert!(
        hdr(&head, "content-type")
            .unwrap_or_default()
            .contains("text/html")
    );
    assert!(head.body.is_empty());

    for traversal in ["/assets/../index.html", "/assets/%2e%2e/index.html"] {
        let res = send(&app, Method::GET, traversal, &[]).await?;
        assert_eq!(res.status, StatusCode::NOT_FOUND, "{traversal}");
    }
    Ok(())
}

#[tokio::test]
async fn ac_22_security_headers_match_helmet_and_permissions_policy_on_page_and_api() -> TestResult
{
    let web = TempDir::new("monsport-headers")?;
    seed_web(&web)?;
    let app = router_with(Some(web.path()), None)?;

    let page = send(&app, Method::GET, "/san", &[("accept", "text/html")]).await?;
    assert_eq!(page.status, StatusCode::OK);
    let api = send(&app, Method::GET, "/api/auth/providers", &[]).await?;
    assert_eq!(api.status, StatusCode::OK);

    for res in [&page, &api] {
        assert_eq!(hdr(res, "x-powered-by"), None);
        assert_eq!(hdr(res, "cross-origin-opener-policy"), None);
        assert_eq!(hdr(res, "x-content-type-options"), Some("nosniff"));
        assert_eq!(hdr(res, "x-frame-options"), Some("SAMEORIGIN"));
        assert_eq!(
            hdr(res, "referrer-policy"),
            Some("strict-origin-when-cross-origin")
        );
        let hsts = hdr(res, "strict-transport-security").unwrap_or_default();
        assert!(hsts.contains("max-age="), "{hsts}");
        let perm = hdr(res, "permissions-policy").unwrap_or_default();
        assert!(perm.contains("camera=()"), "{perm}");
        assert!(perm.contains("geolocation=()"), "{perm}");

        let csp = hdr(res, "content-security-policy").unwrap_or_default();
        assert!(csp.contains("default-src 'self'"), "{csp}");
        assert!(csp.contains("script-src 'self'"), "{csp}");
        assert!(csp.contains("object-src 'none'"), "{csp}");
        assert!(csp.contains("frame-ancestors 'self'"), "{csp}");
        assert!(csp.contains("font-src 'self'"), "{csp}");
        assert!(csp.contains("style-src 'self'"), "{csp}");
        assert!(!csp.contains("https://fonts.googleapis.com"), "{csp}");
        assert!(!csp.contains("https://fonts.gstatic.com"), "{csp}");
        assert!(!csp.contains("form-action"), "{csp}");
        assert!(!csp.contains("upgrade-insecure-requests"), "{csp}");
    }
    Ok(())
}

#[tokio::test]
async fn ac_23_http_caching_immutable_assets_no_cache_etag_304_404_and_api() -> TestResult {
    let web = TempDir::new("monsport-web-cache")?;
    let mobile = TempDir::new("monsport-mobile-cache")?;
    seed_web(&web)?;
    seed_mobile(&mobile)?;
    let app = router_with(Some(web.path()), Some(mobile.path()))?;

    for path in [
        "/assets/main-abc123.js",
        "/app/assets/icon-def456.png",
        "/app/_expo/static/js/web/entry-789.js",
    ] {
        let res = send(&app, Method::GET, path, &[]).await?;
        assert_eq!(res.status, StatusCode::OK, "{path}");
        assert_eq!(
            hdr(&res, "cache-control"),
            Some("public, max-age=31536000, immutable"),
            "{path}"
        );
    }

    for path in [
        "/",
        "/index.html",
        "/chu-san/yeu-cau",
        "/app/",
        "/app/index.html",
        "/app/lich-cua-toi",
    ] {
        let res = send(&app, Method::GET, path, &[("accept", "text/html")]).await?;
        assert_eq!(res.status, StatusCode::OK, "{path}");
        assert_eq!(hdr(&res, "cache-control"), Some("no-cache"), "{path}");
        let etag = hdr(&res, "etag").ok_or("missing etag")?;
        assert!(!etag.is_empty());

        let reval = send(
            &app,
            Method::GET,
            path,
            &[("accept", "text/html"), ("if-none-match", etag)],
        )
        .await?;
        assert_eq!(reval.status, StatusCode::NOT_MODIFIED, "{path}");
        assert!(reval.body.is_empty(), "{path}");
    }

    for path in ["/sw.js", "/manifest.webmanifest", "/icon-192.png"] {
        let res = send(&app, Method::GET, path, &[]).await?;
        assert_eq!(res.status, StatusCode::OK, "{path}");
        assert_eq!(hdr(&res, "cache-control"), Some("no-cache"), "{path}");
        assert!(hdr(&res, "etag").is_some(), "{path}");
    }

    for path in [
        "/assets/missing-123.js",
        "/app/assets/missing-123.js",
        "/app/_expo/static/missing.js",
    ] {
        let res = send(&app, Method::GET, path, &[]).await?;
        assert_eq!(res.status, StatusCode::NOT_FOUND, "{path}");
        let cache_control = hdr(&res, "cache-control").unwrap_or_default();
        assert!(!cache_control.contains("immutable"), "{path}");
    }

    let api = send(&app, Method::GET, "/api/auth/providers", &[]).await?;
    assert_eq!(api.status, StatusCode::OK);
    let api_cache = hdr(&api, "cache-control").unwrap_or_default();
    assert!(!api_cache.contains("public"));
    assert!(!api_cache.contains("max-age"));
    assert!(!api_cache.contains("immutable"));

    Ok(())
}
