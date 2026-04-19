use astroeyes::config::Config;
use astroeyes::storage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env();

    storage::ensure_dir(config.image_path())?;

    let _scheduler = astroeyes::scheduler::start(&config).await?;

    tracing::info!("Scheduler running. Press Ctrl+C to stop.");
    tokio::signal::ctrl_c().await?;

    Ok(())
}
