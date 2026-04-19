use crate::AstroEyes;
use crate::error::SdkError;

pub use astroeyes::observatory::AstroImage;

impl AstroEyes {
    /// Extract images from all configured observatories.
    ///
    /// Returns a flat list of [`AstroImage`] metadata from every enabled
    /// observatory.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # #[tokio::main]
    /// # async fn main() {
    /// # let client = astroeyes_sdk::AstroEyes::builder().build().unwrap();
    /// let images = client.extract_all().await.unwrap();
    /// for img in &images {
    ///     println!("{} — {}", img.title, img.url);
    /// }
    /// # }
    /// ```
    pub async fn extract_all(&self) -> Result<Vec<AstroImage>, SdkError> {
        let extractors = astroeyes::observatory::build_extractors(&self.observatories);
        let mut all_images = Vec::new();

        for extractor in &extractors {
            let images = extractor
                .extract_images(&self.http_client)
                .await?;
            all_images.extend(images);
        }

        Ok(all_images)
    }

    /// Extract images from a single named observatory (e.g. `"jodrell"`).
    ///
    /// Returns an empty list if the observatory name is not recognised.
    pub async fn extract_from(&self, observatory: &str) -> Result<Vec<AstroImage>, SdkError> {
        let names = vec![observatory.trim().to_lowercase()];
        let extractors = astroeyes::observatory::build_extractors(&names);

        let mut images = Vec::new();
        for extractor in &extractors {
            images.extend(extractor.extract_images(&self.http_client).await?);
        }

        Ok(images)
    }

    /// Download an extracted image to the configured image directory.
    ///
    /// Returns the path where the image was saved.
    pub async fn download_image(
        &self,
        image: &AstroImage,
    ) -> Result<std::path::PathBuf, SdkError> {
        let resp = self.http_client.get(&image.url).send().await?;
        let bytes = resp.bytes().await?;

        // Derive filename from URL or title
        let filename = image
            .url
            .rsplit('/')
            .next()
            .unwrap_or("image.jpg")
            .to_string();

        let dest = self.image_dir.join(&filename);
        std::fs::write(&dest, &bytes)?;

        Ok(dest)
    }
}
