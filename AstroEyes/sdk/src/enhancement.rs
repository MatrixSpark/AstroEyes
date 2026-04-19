use std::path::Path;

use crate::AstroEyes;
use crate::error::SdkError;

/// Result of enhancing a single image.
#[derive(Debug)]
pub struct EnhanceResult {
    /// Path to the source image.
    pub source: std::path::PathBuf,
    /// Path to the enhanced output image.
    pub output: std::path::PathBuf,
    /// Scale factor used.
    pub scale: u32,
}

impl AstroEyes {
    /// Enhance a single image file.
    ///
    /// The output is written to the configured `enhanced_dir` with an
    /// `_enhanced` suffix. Returns details about the processed image.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use astroeyes_sdk::AstroEyes;
    /// # let client = AstroEyes::builder().build().unwrap();
    /// let result = client.enhance_image("./images/orion_nebula.jpg", None).unwrap();
    /// println!("Enhanced: {}", result.output.display());
    /// ```
    pub fn enhance_image(
        &self,
        input: impl AsRef<Path>,
        scale: Option<u32>,
    ) -> Result<EnhanceResult, SdkError> {
        let input = input.as_ref();
        let scale = scale.unwrap_or(self.default_scale);

        let stem = input
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| SdkError::Config("invalid input filename".into()))?;

        let ext = input
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("jpg");

        let output_name = format!("{stem}_enhanced.{ext}");
        let output = self.enhanced_dir.join(&output_name);

        astroeyes::enhancements::upscale_image(input, &output, scale)?;

        Ok(EnhanceResult {
            source: input.to_path_buf(),
            output,
            scale,
        })
    }

    /// Enhance all images in the configured `image_dir`.
    ///
    /// Returns the number of images successfully enhanced. Already-enhanced
    /// and previously processed images are skipped.
    pub fn enhance_all(&self, scale: Option<u32>) -> Result<u32, SdkError> {
        let scale = scale.unwrap_or(self.default_scale);
        let count =
            astroeyes::enhancements::enhance_directory(&self.image_dir, &self.enhanced_dir, scale)?;
        Ok(count)
    }

    /// Enhance all images found in a specific directory.
    ///
    /// Results are written to `output_dir`. Returns the number of images processed.
    pub fn enhance_directory(
        &self,
        input_dir: impl AsRef<Path>,
        output_dir: impl AsRef<Path>,
        scale: Option<u32>,
    ) -> Result<u32, SdkError> {
        let scale = scale.unwrap_or(self.default_scale);
        let count = astroeyes::enhancements::enhance_directory(
            input_dir.as_ref(),
            output_dir.as_ref(),
            scale,
        )?;
        Ok(count)
    }
}
