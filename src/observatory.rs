pub mod jodrell;

use std::fmt;

/// Metadata about an extracted astronomical image.
#[derive(Debug, Clone)]
pub struct AstroImage {
    pub observatory: String,
    pub title: String,
    pub url: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Errors during image extraction.
#[derive(Debug)]
pub enum ExtractError {
    Http(reqwest::Error),
    Parse(String),
    Io(std::io::Error),
}

impl fmt::Display for ExtractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExtractError::Http(e) => write!(f, "HTTP error: {e}"),
            ExtractError::Parse(msg) => write!(f, "Parse error: {msg}"),
            ExtractError::Io(e) => write!(f, "IO error: {e}"),
        }
    }
}

impl From<reqwest::Error> for ExtractError {
    fn from(e: reqwest::Error) -> Self {
        ExtractError::Http(e)
    }
}

impl From<std::io::Error> for ExtractError {
    fn from(e: std::io::Error) -> Self {
        ExtractError::Io(e)
    }
}

/// Trait for observatory image extractors.
#[async_trait::async_trait]
pub trait Observatory: Send + Sync {
    fn name(&self) -> &str;
    async fn extract_images(
        &self,
        client: &reqwest::Client,
    ) -> Result<Vec<AstroImage>, ExtractError>;
}

/// Build extractors for the given observatory names.
pub fn build_extractors(names: &[String]) -> Vec<Box<dyn Observatory>> {
    let mut extractors: Vec<Box<dyn Observatory>> = Vec::new();
    for name in names {
        match name.as_str() {
            "jodrell" => extractors.push(Box::new(jodrell::JodrellExtractor)),
            other => tracing::warn!("Unknown observatory: {other}"),
        }
    }
    extractors
}
