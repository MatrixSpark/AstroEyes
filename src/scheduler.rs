use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};

use crate::config::Config;
use crate::enhancements;
use crate::observatory::{self, Observatory};

/// Start the cron scheduler that periodically fetches images.
pub async fn start(config: &Config) -> Result<JobScheduler, Box<dyn std::error::Error>> {
    let sched = JobScheduler::new().await?;

    let extractors = observatory::build_extractors(&config.enabled_observatories);
    let timeout = std::time::Duration::from_secs(config.request_timeout_secs);
    let image_dir = config.image_dir.clone();
    let cron_expr = config.fetch_cron.clone();
    let enhance = config.enhance_after_fetch;

    let extractors: Arc<Vec<Box<dyn Observatory>>> = Arc::new(extractors);

    let job = Job::new_async(cron_expr.as_str(), move |_uuid, _lock| {
        let extractors = Arc::clone(&extractors);
        let image_dir = image_dir.clone();
        let timeout = timeout;
        let enhance = enhance;
        Box::pin(async move {
            let client = reqwest::Client::builder()
                .timeout(timeout)
                .build()
                .expect("failed to build HTTP client");

            for extractor in extractors.iter() {
                match extractor.extract_images(&client).await {
                    Ok(images) => {
                        tracing::info!(
                            "{}: extracted {} images (dir={})",
                            extractor.name(),
                            images.len(),
                            image_dir
                        );
                    }
                    Err(e) => {
                        tracing::error!("{}: extraction failed: {e}", extractor.name());
                    }
                }
            }

            // Run local enhancement after extraction if configured.
            if enhance {
                let input_dir = std::path::Path::new(&image_dir);
                let output_dir = input_dir.join("enhanced");
                match enhancements::enhance_directory(input_dir, &output_dir, 2) {
                    Ok(n) => tracing::info!("Enhanced {n} images (Lanczos3 + unsharp mask)"),
                    Err(e) => tracing::error!("Enhancement pass failed: {e}"),
                }
            }
        })
    })?;

    sched.add(job).await?;
    sched.start().await?;

    tracing::info!("Scheduler started with cron expression: {cron_expr}");
    Ok(sched)
}
