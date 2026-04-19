use axum::{
    response::{Html, Json},
    routing::get,
    Router,
};
use tower_http::cors::CorsLayer;

use crate::config::Config;

const HOMEPAGE_HTML: &str = include_str!("../AstroEyes/Homepage.html");
const EMERLINC_HTML: &str = include_str!("../designCband/eMerlinC.html");
const SPARAMS_JSON: &str = include_str!("../rx_eMerlin_C_sparams.json");

/// Build the Axum router with a health endpoint and tabbed UI.
pub fn build_router() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/", get(serve_tabbed_ui))
        .route("/tab/enhancement", get(serve_homepage))
        .route("/tab/cband", get(serve_emerlinc))
        .route("/data/sparams.json", get(serve_sparams))
        .layer(CorsLayer::permissive())
}

async fn serve_homepage() -> Html<&'static str> {
    Html(HOMEPAGE_HTML)
}

async fn serve_emerlinc() -> Html<&'static str> {
    Html(EMERLINC_HTML)
}

async fn serve_sparams() -> Json<serde_json::Value> {
    Json(serde_json::from_str(SPARAMS_JSON).unwrap())
}

async fn serve_tabbed_ui() -> Html<String> {
    Html(build_tabbed_html())
}

fn build_tabbed_html() -> String {
    format!(r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>AstroEyes</title>
  <link rel="icon" type="image/x-icon" href="data:image/x-icon;base64,{}">
  <style>
    * {{ margin: 0; padding: 0; box-sizing: border-box; }}
    body {{
      font-family: 'Segoe UI', system-ui, -apple-system, sans-serif;
      background: #0d1117;
      color: #e6edf3;
      min-height: 100vh;
      display: flex;
      flex-direction: column;
    }}
    .app-bar {{
      background: linear-gradient(135deg, #161b22, #1a1f2e);
      border-bottom: 1px solid #30363d;
      padding: 0.75rem 1.5rem;
      display: flex;
      align-items: center;
      gap: 1.5rem;
    }}
    .app-bar .logo {{
      display: flex;
      align-items: center;
      gap: 0.5rem;
    }}
    .app-bar .logo h1 {{
      font-size: 1.2rem;
      font-weight: 700;
      background: linear-gradient(90deg, #58a6ff, #bc8cff);
      -webkit-background-clip: text;
      -webkit-text-fill-color: transparent;
    }}
    .tab-strip {{
      display: flex;
      gap: 0.25rem;
      margin-left: 1rem;
    }}
    .tab-btn {{
      padding: 0.5rem 1.25rem;
      border: 1px solid transparent;
      border-bottom: none;
      border-radius: 8px 8px 0 0;
      background: transparent;
      color: #8b949e;
      font-size: 0.85rem;
      font-weight: 500;
      cursor: pointer;
      transition: all 0.15s;
    }}
    .tab-btn:hover {{
      background: rgba(88, 166, 255, 0.06);
      color: #c9d1d9;
    }}
    .tab-btn.active {{
      background: #0d1117;
      border-color: #30363d;
      color: #58a6ff;
      font-weight: 600;
    }}
    .tab-content {{
      flex: 1;
      position: relative;
    }}
    .tab-content iframe {{
      width: 100%;
      height: 100%;
      border: none;
      position: absolute;
      top: 0;
      left: 0;
    }}
    .tab-content iframe.hidden {{
      visibility: hidden;
      pointer-events: none;
    }}
  </style>
</head>
<body>
  <div class="app-bar">
    <div class="logo">
      <span style="font-size:1.4rem">🔭</span>
      <h1>AstroEyes</h1>
    </div>
    <div class="tab-strip">
      <button class="tab-btn active" onclick="switchTab('enhancement', this)">
        Image Enhancement
      </button>
      <button class="tab-btn" onclick="switchTab('cband', this)">
        C-Band Design
      </button>
    </div>
  </div>
  <div class="tab-content">
    <iframe id="frame-enhancement" src="/tab/enhancement"></iframe>
    <iframe id="frame-cband" src="/tab/cband" class="hidden"></iframe>
  </div>
  <script>
    function switchTab(name, btn) {{
      document.querySelectorAll('.tab-btn').forEach(b => b.classList.remove('active'));
      btn.classList.add('active');
      document.querySelectorAll('.tab-content iframe').forEach(f => f.classList.add('hidden'));
      document.getElementById('frame-' + name).classList.remove('hidden');
    }}
  </script>
</body>
</html>"##, favicon_base64())
}

fn favicon_base64() -> String {
    use base64::Engine;
    let ico_bytes = include_bytes!("../assets/icon.ico");
    base64::engine::general_purpose::STANDARD.encode(ico_bytes)
}

/// Run the HTTP server on the configured port.
pub async fn run(config: &Config, router: Router) -> Result<(), Box<dyn std::error::Error>> {
    let addr = format!("0.0.0.0:{}", config.port);
    tracing::info!("Listening on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
