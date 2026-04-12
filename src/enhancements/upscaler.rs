use std::path::Path;

use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};

/// Errors that can occur during image enhancement.
#[derive(Debug)]
pub enum e1Error {
    Io(std::io::Error),
    Image(image::ImageError),
}

impl std::fmt::Display for e1Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            e1Error::Io(e) => write!(f, "IO error: {e}"),
            e1Error::Image(e) => write!(f, "Image error: {e}"),
        }
    }
}

impl std::error::Error for e1Error {}

impl From<std::io::Error> for e1Error {
    fn from(e: std::io::Error) -> Self {
        e1Error::Io(e)
    }
}

impl From<image::ImageError> for e1Error {
    fn from(e: image::ImageError) -> Self {
        e1Error::Image(e)
    }
}

/// Apply an unsharp mask to sharpen the image.
///
/// `sigma` controls the blur radius and `amount` controls how much
/// sharpening is applied (values > 1.0 give strong sharpening).
fn unsharp_mask(img: &DynamicImage, sigma: f32, amount: f32) -> DynamicImage {
    let blurred = img.blur(sigma);
    let (w, h) = img.dimensions();
    let orig = img.to_rgba8();
    let blur = blurred.to_rgba8();

    let mut out = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(w, h);

    for (x, y, orig_pixel) in orig.enumerate_pixels() {
        let blur_pixel = blur.get_pixel(x, y);
        let mut channels = [0u8; 4];
        for i in 0..3 {
            let o = orig_pixel[i] as f32;
            let b = blur_pixel[i] as f32;
            let sharpened = o + amount * (o - b);
            channels[i] = sharpened.clamp(0.0, 255.0) as u8;
        }
        channels[3] = orig_pixel[3]; // preserve alpha
        out.put_pixel(x, y, Rgba(channels));
    }

    DynamicImage::ImageRgba8(out)
}

/// Upscale and sharpen an image using Lanczos3 resampling + unsharp mask.
///
/// The image is upscaled by `scale` factor (default 2x) using Lanczos3,
/// then sharpened with an unsharp mask for crisp astronomical detail.
pub fn upscale_image(
    image_path: &Path,
    output_path: &Path,
    scale: u32,
) -> Result<(), e1Error> {
    let img = image::open(image_path)?;
    let (w, h) = img.dimensions();

    let new_w = w * scale;
    let new_h = h * scale;

    // Lanczos3 produces the sharpest upscaling of the available filters.
    let upscaled = img.resize_exact(new_w, new_h, FilterType::Lanczos3);

    // Apply unsharp mask: sigma=1.5, amount=0.8 — good for astro images.
    let sharpened = unsharp_mask(&upscaled, 1.5, 0.8);

    sharpened.save(output_path)?;

    Ok(())
}

/// Enhance all images in `input_dir`, writing results to `output_dir`.
///
/// Enhanced images keep the original filename with an `_enhanced` suffix.
/// Already-enhanced images are skipped.
pub fn enhance_directory(
    input_dir: &Path,
    output_dir: &Path,
    scale: u32,
) -> Result<u32, e1Error> {
    std::fs::create_dir_all(output_dir)?;
    let mut count = 0u32;

    for entry in std::fs::read_dir(input_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp") {
            continue;
        }

        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image");

        if stem.ends_with("_enhanced") {
            continue;
        }

        let output_name = format!("{stem}_enhanced.{ext}");
        let output_path = output_dir.join(&output_name);

        if output_path.exists() {
            continue;
        }

        match upscale_image(&path, &output_path, scale) {
            Ok(()) => {
                tracing::info!("Enhanced: {stem} -> {output_name}");
                count += 1;
            }
            Err(e) => {
                tracing::error!("Failed to enhance {stem}: {e}");
            }
        }
    }

    Ok(count)
}
