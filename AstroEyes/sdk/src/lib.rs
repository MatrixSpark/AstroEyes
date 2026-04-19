//! # astroeyes-sdk
//!
//! High-level SDK client for the **astroeyes** astronomical image processing library.
//!
//! Provides a clean, ergonomic API for:
//! - **Extracting** images from UK observatories (Jodrell Bank and more)
//! - **Enhancing** images with Lanczos3 upscaling + unsharp-mask sharpening
//! - **Downloading** extracted images to a local directory
//!
//! # Quick Start
//!
//! ```no_run
//! use astroeyes_sdk::AstroEyes;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = AstroEyes::builder()
//!         .image_dir("./images")
//!         .enhanced_dir("./enhanced_images")
//!         .observatory("jodrell")
//!         .build()?;
//!
//!     // Extract image metadata from all configured observatories
//!     let images = client.extract_all().await?;
//!     println!("Found {} images", images.len());
//!
//!     // Download the first image
//!     if let Some(img) = images.first() {
//!         let path = client.download_image(img).await?;
//!         println!("Downloaded to {}", path.display());
//!
//!         // Enhance (2x Lanczos3 + unsharp mask)
//!         let result = client.enhance_image(&path, None)?;
//!         println!("Enhanced: {}", result.output.display());
//!     }
//!
//!     Ok(())
//! }
//! ```

mod builder;
mod enhancement;
mod error;
mod extraction;

pub use builder::AstroEyesBuilder;
pub use enhancement::EnhanceResult;
pub use error::SdkError;
pub use extraction::AstroImage;

/// The main SDK client for astronomical image extraction and enhancement.
///
/// Create one via [`AstroEyes::builder()`], configure it, then call
/// extraction and enhancement methods.
pub struct AstroEyes {
    pub(crate) image_dir: std::path::PathBuf,
    pub(crate) enhanced_dir: std::path::PathBuf,
    pub(crate) observatories: Vec<String>,
    pub(crate) default_scale: u32,
    pub(crate) http_client: reqwest::Client,
}

impl AstroEyes {
    /// Create a new [`AstroEyesBuilder`] with sensible defaults.
    pub fn builder() -> AstroEyesBuilder {
        AstroEyesBuilder::default()
    }

    /// Returns the configured image directory path.
    pub fn image_dir(&self) -> &std::path::Path {
        &self.image_dir
    }

    /// Returns the configured enhanced-output directory path.
    pub fn enhanced_dir(&self) -> &std::path::Path {
        &self.enhanced_dir
    }

    /// Returns the list of enabled observatory names.
    pub fn observatories(&self) -> &[String] {
        &self.observatories
    }

    /// Returns the default upscale factor.
    pub fn default_scale(&self) -> u32 {
        self.default_scale
    }
}
