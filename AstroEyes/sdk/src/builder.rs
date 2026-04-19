use std::path::PathBuf;
use std::time::Duration;

use crate::AstroEyes;
use crate::error::SdkError;

/// Builder for constructing an [`AstroEyes`] client with custom configuration.
///
/// # Example
///
/// ```no_run
/// use astroeyes_sdk::AstroEyes;
///
/// let client = AstroEyes::builder()
///     .image_dir("./my_images")
///     .enhanced_dir("./my_enhanced")
///     .timeout(std::time::Duration::from_secs(60))
///     .observatory("jodrell")
///     .build()
///     .unwrap();
/// ```
pub struct AstroEyesBuilder {
    pub(crate) image_dir: PathBuf,
    pub(crate) enhanced_dir: PathBuf,
    pub(crate) timeout: Duration,
    pub(crate) observatories: Vec<String>,
    pub(crate) default_scale: u32,
}

impl Default for AstroEyesBuilder {
    fn default() -> Self {
        Self {
            image_dir: PathBuf::from("./images"),
            enhanced_dir: PathBuf::from("./enhanced_images"),
            timeout: Duration::from_secs(30),
            observatories: vec!["jodrell".to_string()],
            default_scale: 2,
        }
    }
}

impl AstroEyesBuilder {
    /// Set the directory where downloaded images are stored.
    pub fn image_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.image_dir = path.into();
        self
    }

    /// Set the directory where enhanced images are written.
    pub fn enhanced_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.enhanced_dir = path.into();
        self
    }

    /// Set the HTTP request timeout for observatory scraping.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Add an observatory to scrape (e.g. `"jodrell"`).
    pub fn observatory(mut self, name: impl Into<String>) -> Self {
        let name = name.into().trim().to_lowercase();
        if !self.observatories.contains(&name) {
            self.observatories.push(name);
        }
        self
    }

    /// Replace the default observatory list.
    pub fn observatories(mut self, names: Vec<String>) -> Self {
        self.observatories = names.into_iter().map(|n| n.trim().to_lowercase()).collect();
        self
    }

    /// Set the default upscale factor (default: 2).
    pub fn default_scale(mut self, scale: u32) -> Self {
        self.default_scale = scale;
        self
    }

    /// Build the [`AstroEyes`] client.
    ///
    /// Creates the image and enhanced directories if they don't exist.
    pub fn build(self) -> Result<AstroEyes, SdkError> {
        if self.default_scale == 0 {
            return Err(SdkError::Config("scale must be >= 1".into()));
        }

        std::fs::create_dir_all(&self.image_dir)?;
        std::fs::create_dir_all(&self.enhanced_dir)?;

        let http_client = reqwest::Client::builder()
            .timeout(self.timeout)
            .build()
            .map_err(SdkError::Http)?;

        Ok(AstroEyes {
            image_dir: self.image_dir,
            enhanced_dir: self.enhanced_dir,
            observatories: self.observatories,
            default_scale: self.default_scale,
            http_client,
        })
    }
}
