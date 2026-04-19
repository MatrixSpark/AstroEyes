use std::path::Path;

/// Configuration loaded from environment variables.
pub struct Config {
    pub port: u16,
    pub image_dir: String,
    pub fetch_cron: String,
    pub enabled_observatories: Vec<String>,
    pub request_timeout_secs: u64,
    pub stability_api_key: Option<String>,
    pub enhance_after_fetch: bool,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            port: std::env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3000),
            image_dir: std::env::var("IMAGE_DIR").unwrap_or_else(|_| "./images".to_string()),
            fetch_cron: std::env::var("FETCH_CRON")
                .unwrap_or_else(|_| "0 */30 * * * *".to_string()),
            enabled_observatories: std::env::var("ENABLED_OBSERVATORIES")
                .unwrap_or_else(|_| "jodrell".to_string())
                .split(',')
                .map(|s| s.trim().to_lowercase())
                .collect(),
            request_timeout_secs: std::env::var("REQUEST_TIMEOUT_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30),
            stability_api_key: std::env::var("STABILITY_API_KEY").ok(),
            enhance_after_fetch: std::env::var("ENHANCE_AFTER_FETCH")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(true),
        }
    }

    pub fn image_path(&self) -> &Path {
        Path::new(&self.image_dir)
    }
}
