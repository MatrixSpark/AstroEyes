use astroeyes::config::Config;
use astroeyes::server;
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

    // Ensure image output directory exists
    storage::ensure_dir(config.image_path())?;

    // Start the cron scheduler
    let _scheduler = astroeyes::scheduler::start(&config).await?;

    // Build and run the HTTP server
    let router = server::build_router();
    server::run(&config, router).await?;

    Ok(())
}
