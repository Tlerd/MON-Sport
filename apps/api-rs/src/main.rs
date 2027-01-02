#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, unsafe_code)]

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use monsport_api::app::{AppState, AuthState, api_router, with_state};
use monsport_api::config::{Config, ConfigError};
use monsport_api::modules::auth::google::GoogleState;
use monsport_api::modules::database::{
    Clock, SystemClock, health_pool, main_pool, migrate_database,
};
use monsport_api::modules::export::{ExportUserArgs, export_user, parse_export_args};
use monsport_api::modules::express_parity::express_parity_with_static;
use monsport_api::modules::matches::lobby::{Lobby, LobbyCaps};
use monsport_api::modules::oauth::OAuthState;
use monsport_api::modules::otp::OtpState;
use monsport_api::modules::push::{PushWorker, Vapid, WebPushSender};
use monsport_api::modules::retention::start_retention_purge;
use monsport_api::serve_web::StaticDirs;
use sqlx::PgPool;
use sqlx::postgres::PgConnectOptions;
use tokio::sync::watch;
use tokio::task::JoinHandle;

const PUSH_DRAIN: Duration = Duration::from_secs(7);

enum Command {
    Serve,
    Migrate,
    ExportUser(ExportUserArgs),
}

fn parse_command() -> Result<Command, Box<dyn std::error::Error>> {
    let mut args = std::env::args();
    let _bin = args.next();
    match args.next().as_deref() {
        None | Some("serve") => {
            if let Some(extra) = args.next() {
                return Err(format!("Unexpected argument: {extra}").into());
            }
            Ok(Command::Serve)
        }
        Some("migrate") => {
            if let Some(extra) = args.next() {
                return Err(format!("Unexpected argument: {extra}").into());
            }
            Ok(Command::Migrate)
        }
        Some("export-user") => Ok(Command::ExportUser(parse_export_args(args)?)),
        Some(other) => Err(format!("Unknown command: {other}").into()),
    }
}

fn database_url_from_env() -> Result<String, ConfigError> {
    std::env::var("DATABASE_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or(ConfigError::MissingDatabaseUrl)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    match parse_command()? {
        Command::Migrate => {
            let url = database_url_from_env()?;
            migrate_database(&url).await?;
            Ok(())
        }
        Command::ExportUser(args) => {
            let url = database_url_from_env()?;
            let pool = main_pool(&url, 1)?;
            let doc = export_user(&pool, &SystemClock, args.id, &args.requester, &args.basis)
                .await
                .map_err(|err| format!("{err:?}"))?;
            println!("{}", serde_json::to_string_pretty(&doc)?);
            Ok(())
        }
        Command::Serve => serve().await,
    }
}

async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let auth = AuthState::from_config(&config);
    auth.passwords.warm()?;
    let oauth = OAuthState::new(
        config.public_origin.as_deref(),
        config.cimd_hosts.as_deref(),
    );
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
            api_router().merge(router(clock, lobby.clone(), oauth.fetcher.clone())),
        )
    };
    #[cfg(not(feature = "test-hooks"))]
    let (clock, router) = (Arc::new(SystemClock) as Arc<dyn Clock>, api_router());

    let (stop_workers, stopping) = watch::channel(false);
    let push = start_push(&config, db.clone(), clock.clone(), stopping.clone())?;
    let retention = start_retention_purge(db.clone(), clock.clone(), stopping);

    let static_dirs = StaticDirs::from(&config);
    let app = express_parity_with_static(
        with_state(
            router,
            AppState {
                db,
                health_pool: health,
                clock,
                auth,
                lobby: lobby.clone(),
                vapid: config.vapid.clone().map(Arc::new),
                oauth,
                otp: OtpState::new(config.otp.clone()),
                google: GoogleState::new(config.google.clone()),
            },
        ),
        static_dirs,
    );
    let listener = tokio::net::TcpListener::bind(config.addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown().await;
        lobby.close();
        stop_workers.send_replace(true);
    })
    .await?;
    if let Some(push) = push
        && tokio::time::timeout(PUSH_DRAIN, push).await.is_err()
    {
        eprintln!("Push sends still running at shutdown");
    }
    let _ = tokio::time::timeout(Duration::from_secs(2), retention).await;
    Ok(())
}

fn start_push(
    config: &Config,
    db: PgPool,
    clock: Arc<dyn Clock>,
    stopping: watch::Receiver<bool>,
) -> Result<Option<JoinHandle<()>>, Box<dyn std::error::Error>> {
    if !config.push_listen {
        return Ok(None);
    }
    let Some(vapid) = config.vapid.clone() else {
        eprintln!("Web Push is off");
        return Ok(None);
    };
    if !Vapid::is_valid(&vapid) {
        eprintln!("Web Push is off (invalid VAPID keys)");
        return Ok(None);
    }
    let options = config
        .database_url
        .parse::<PgConnectOptions>()?
        .options([("TimeZone", "UTC")]);
    let worker = Arc::new(PushWorker {
        db,
        clock,
        vapid: Arc::new(vapid),
        sender: WebPushSender::new()?,
        timeout: config.push_timeout,
    });
    Ok(Some(worker.listen(options, stopping)))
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
