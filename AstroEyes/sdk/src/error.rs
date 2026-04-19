use std::fmt;

/// Unified error type for the AstroEyes SDK.
#[derive(Debug)]
pub enum SdkError {
    /// Image processing errors (upscale, sharpen, etc.)
    Enhancement(String),
    /// Observatory extraction / scraping errors.
    Extraction(String),
    /// HTTP / network errors.
    Http(reqwest::Error),
    /// File-system I/O errors.
    Io(std::io::Error),
    /// Invalid configuration or builder state.
    Config(String),
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SdkError::Enhancement(msg) => write!(f, "enhancement error: {msg}"),
            SdkError::Extraction(msg) => write!(f, "extraction error: {msg}"),
            SdkError::Http(e) => write!(f, "HTTP error: {e}"),
            SdkError::Io(e) => write!(f, "IO error: {e}"),
            SdkError::Config(msg) => write!(f, "config error: {msg}"),
        }
    }
}

impl std::error::Error for SdkError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SdkError::Http(e) => Some(e),
            SdkError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for SdkError {
    fn from(e: reqwest::Error) -> Self {
        SdkError::Http(e)
    }
}

impl From<std::io::Error> for SdkError {
    fn from(e: std::io::Error) -> Self {
        SdkError::Io(e)
    }
}

impl From<astroeyes::enhancements::e1Error> for SdkError {
    fn from(e: astroeyes::enhancements::e1Error) -> Self {
        SdkError::Enhancement(e.to_string())
    }
}

impl From<astroeyes::observatory::ExtractError> for SdkError {
    fn from(e: astroeyes::observatory::ExtractError) -> Self {
        SdkError::Extraction(e.to_string())
    }
}
