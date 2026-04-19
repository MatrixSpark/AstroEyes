use super::{AstroImage, ExtractError, Observatory};
use chrono::Utc;
use scraper::{Html, Selector};

/// Extracts astronomical images from Jodrell Bank Observatory (University of Manchester).
/// Scrapes their public gallery / image of the day pages.
pub struct JodrellExtractor;

#[async_trait::async_trait]
impl Observatory for JodrellExtractor {
    fn name(&self) -> &str {
        "jodrell"
    }

    async fn extract_images(
        &self,
        client: &reqwest::Client,
    ) -> Result<Vec<AstroImage>, ExtractError> {
        let url = "https://www.jodrellbank.net/visit/whats-here/";
        let resp = client.get(url).send().await?.text().await?;
        let document = Html::parse_document(&resp);

        let img_selector = Selector::parse("img[src]")
            .map_err(|e| ExtractError::Parse(format!("selector error: {e:?}")))?;

        let mut images = Vec::new();
        for element in document.select(&img_selector) {
            let src = match element.value().attr("src") {
                Some(s) => s,
                None => continue,
            };

            if src.contains("icon") || src.contains("logo") || src.contains("favicon") {
                continue;
            }

            // Only include reasonably sized images (skip thumbnails by checking URL patterns)
            if src.contains("-150x150") || src.contains("-50x50") {
                continue;
            }

            let full_url = if src.starts_with("http") {
                src.to_string()
            } else {
                format!("https://www.jodrellbank.net{src}")
            };

            let title = element
                .value()
                .attr("alt")
                .unwrap_or("Jodrell Bank image")
                .to_string();

            images.push(AstroImage {
                observatory: "Jodrell Bank Observatory".into(),
                title,
                url: full_url,
                timestamp: Utc::now(),
            });
        }

        tracing::info!("Jodrell Bank: found {} images", images.len());
        Ok(images)
    }
}
