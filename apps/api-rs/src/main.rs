#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]

use std::net::SocketAddr;
use std::sync::Arc;

use monsport_api::app::{AppState, AuthState, api_router};
use monsport_api::config::Config;
use monsport_api::modules::database::{Clock, health_pool, main_pool};
use monsport_api::modules::express_parity::express_parity;
use monsport_api::modules::matches::lobby::{Lobby, LobbyCaps};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let auth = AuthState::from_config(&config);
    auth.passwords.warm()?;
    let db = main_pool(&config.database_url, config.pool_max)?;
    let health = health_pool(&config.database_url, config.health_pool_max)?;

    let lobby = Lobby::new(LobbyCaps::from_lookup(|key| std::env::var(key).ok()));
    if config.lobby_listen {
        lobby.listen(config.database_url.clone());
    }

    #[cfg(feature = "test-hooks")]
    let (clock, router) = {
        use monsport_api::modules::test_hooks::{TestClock, router};
        let clock = Arc::new(TestClock::default());
        (
            clock.clone() as Arc<dyn Clock>,
            api_router().merge(router(clock, lobby.clone())),
        )
    };
    #[cfg(not(feature = "test-hooks"))]
    let (clock, router) = (
        Arc::new(monsport_api::modules::database::SystemClock) as Arc<dyn Clock>,
        api_router(),
    );

    let app = express_parity(router.with_state(AppState {
        db,
        health_pool: health,
        clock,
        auth,
        lobby: lobby.clone(),
    }));
    let listener = tokio::net::TcpListener::bind(config.addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown().await;
        lobby.close();
    })
    .await?;
    Ok(())
}

async fn shutdown() {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                if signal.recv().await.is_none() {
                    std::future::pending::<()>().await;
                }
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}
