use std::sync::Arc;

use monsport_api::app::{AppState, api_router};
use monsport_api::config::Config;
use monsport_api::modules::database::{Clock, health_pool, main_pool};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let db = main_pool(&config.database_url, config.pool_max)?;
    let health = health_pool(&config.database_url, config.health_pool_max)?;

    #[cfg(feature = "test-hooks")]
    let (clock, router) = {
        use monsport_api::modules::test_hooks::{TestClock, router};
        let clock = Arc::new(TestClock::default());
        (
            clock.clone() as Arc<dyn Clock>,
            api_router().merge(router(clock)),
        )
    };
    #[cfg(not(feature = "test-hooks"))]
    let (clock, router) = (
        Arc::new(monsport_api::modules::database::SystemClock) as Arc<dyn Clock>,
        api_router(),
    );

    let app = router.with_state(AppState {
        db,
        health_pool: health,
        clock,
    });
    let listener = tokio::net::TcpListener::bind(config.addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
}
