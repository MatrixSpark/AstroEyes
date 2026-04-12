use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;

use crate::config::Config;

/// Build the Axum router with a health endpoint.
pub fn build_router() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .layer(CorsLayer::permissive())
}

/// Run the HTTP server on the configured port.
pub async fn run(config: &Config, router: Router) -> Result<(), Box<dyn std::error::Error>> {
    let addr = format!("0.0.0.0:{}", config.port);
    tracing::info!("Listening on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
