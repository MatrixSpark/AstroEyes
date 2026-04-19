use axum::{
    response::{Html, Json},
    routing::get,
    Router,
};
use tower_http::cors::CorsLayer;

use crate::config::Config;

const HOMEPAGE_HTML: &str = include_str!("../AstroEyes/Homepage.html");
const EMERLINC_HTML: &str = include_str!("../designCband/designC.html");
const VHDL_HTML: &str = include_str!("../designCband/waveforms.html");
const SPARAMS_JSON: &str = include_str!("../rx_eMerlin_C_sparams.json");
const ADC_HTML: &str = include_str!("../designCband/designC_ADC12DJ3200.html");
const ADC_SPARAMS_JSON: &str = include_str!("../designCband/rx_ADC12DJ3200_sparams.json");
const FAVICON_ICO: &[u8] = include_bytes!("../assets/icon.ico");

/// Build the Axum router with a health endpoint and tabbed UI.
pub fn build_router() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/", get(serve_homepage))
        .route("/favicon.ico", get(serve_favicon))
        .route("/tab/cband", get(serve_emerlinc))
        .route("/tab/vhdl", get(serve_vhdl))
        .route("/tab/adc", get(serve_adc))
        .route("/data/sparams.json", get(serve_sparams))
        .route("/data/adc_sparams.json", get(serve_adc_sparams))
        .layer(CorsLayer::permissive())
}

async fn serve_homepage() -> Html<&'static str> {
    Html(HOMEPAGE_HTML)
}

async fn serve_emerlinc() -> Html<&'static str> {
    Html(EMERLINC_HTML)
}

async fn serve_vhdl() -> Html<&'static str> {
    Html(VHDL_HTML)
}

async fn serve_sparams() -> Json<serde_json::Value> {
    Json(serde_json::from_str(SPARAMS_JSON).unwrap())
}

async fn serve_adc() -> Html<&'static str> {
    Html(ADC_HTML)
}

async fn serve_adc_sparams() -> Json<serde_json::Value> {
    Json(serde_json::from_str(ADC_SPARAMS_JSON).unwrap())
}

async fn serve_favicon() -> impl axum::response::IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "image/x-icon")],
        FAVICON_ICO,
    )
}

/// Run the HTTP server on the configured port.
pub async fn run(config: &Config, router: Router) -> Result<(), Box<dyn std::error::Error>> {
    let addr = format!("0.0.0.0:{}", config.port);
    tracing::info!("Listening on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
