#![forbid(unsafe_code)]

use jokedb::{
    config::{Config, DatabaseConfig},
    persistence::{Database, MariaDbCatalog, SqliteCatalog},
    router,
};
use std::{error::Error, io, process::ExitCode};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("JokeDB failed: {error}");
            let mut cause = error.source();
            while let Some(source) = cause {
                eprintln!("Caused by: {source}");
                cause = source.source();
            }
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error + Send + Sync>> {
    let config = Config::from_env()?;
    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .try_init()?;
    let shutdown = shutdown_signal()?;
    let listener = TcpListener::bind(config.address)
        .await
        .map_err(|e| io::Error::new(e.kind(), format!("Could not bind {}: {e}", config.address)))?;
    let catalog: Database = match config.database {
        DatabaseConfig::Sqlite(path) => SqliteCatalog::open(&path).await?.into(),
        DatabaseConfig::MariaDb(options) => MariaDbCatalog::open(&options).await?.into(),
    };
    tracing::info!(address = %config.address, "JokeDB listening");
    axum::serve(listener, router(catalog.clone()))
        .with_graceful_shutdown(shutdown)
        .await?;
    catalog.close().await;
    Ok(())
}

#[cfg(unix)]
fn shutdown_signal() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(async move {
        tokio::select! { _ = interrupt.recv() => (), _ = terminate.recv() => () }
        tracing::info!("Shutdown requested");
    })
}

#[cfg(not(unix))]
fn shutdown_signal() -> io::Result<impl Future<Output = ()>> {
    Ok(async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "Could not listen for interrupt");
        }
    })
}
