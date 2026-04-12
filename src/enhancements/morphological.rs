use std::path::Path;

use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba, RgbaImage};

use super::e1Error;

/// Enhance a nebula image using morphological sharpening.
///
/// Instead of Gaussian-based unsharp masking, this uses a **median filter**
/// as the blur kernel. The median preserves hard edges (dust-column
/// boundaries, pillar tips) while smoothing noise, producing cleaner
/// sharpening for structured nebulae like the Pillars of Creation.
///
/// The algorithm:
/// 1. Compute a median-filtered version of each colour channel.
/// 2. For each pixel, sharpened = original + amount × (original − median).
/// 3. Clamp to [0, 255].
///
/// Parameters:
/// - `radius`: median filter window half-size (window = 2*radius+1). Typical: 2–4.
/// - `amount`: sharpening strength. 0.0 = no change, 1.0 = moderate, 2.0+ = aggressive.
pub fn morphological_sharpen(
    input_path: &Path,
    output_path: &Path,
    radius: u32,
    amount: f32,
) -> Result<(), e1Error> {
    let img = image::open(input_path)?;
    let (w, h) = img.dimensions();
    let rgba = img.to_rgba8();

    let median = median_filter(&rgba, w, h, radius);

    let mut out = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(w, h);

    for y in 0..h {
        for x in 0..w {
            let orig = rgba.get_pixel(x, y);
            let med = median.get_pixel(x, y);
            let mut channels = [0u8; 4];

            for c in 0..3 {
                let o = orig[c] as f32;
                let m = med[c] as f32;
                let sharpened = o + amount * (o - m);
                channels[c] = sharpened.clamp(0.0, 255.0) as u8;
            }
            channels[3] = orig[3]; // preserve alpha

            out.put_pixel(x, y, Rgba(channels));
        }
    }

    DynamicImage::ImageRgba8(out).save(output_path)?;
    Ok(())
}

/// Batch-enhance all images in a directory using morphological sharpening.
///
/// Output files receive a `_morph_sharpened` suffix.
pub fn morphological_sharpen_directory(
    input_dir: &Path,
    output_dir: &Path,
    radius: u32,
    amount: f32,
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

        if stem.ends_with("_enhanced") || stem.ends_with("_morph_sharpened") {
            continue;
        }

        let output_name = format!("{stem}_morph_sharpened.{ext}");
        let output_path = output_dir.join(&output_name);

        if output_path.exists() {
            continue;
        }

        match morphological_sharpen(&path, &output_path, radius, amount) {
            Ok(()) => {
                tracing::info!("Morph-sharpened: {stem} -> {output_name}");
                count += 1;
            }
            Err(e) => {
                tracing::error!("Failed to morph-sharpen {stem}: {e}");
            }
        }
    }

    Ok(count)
}

/// Per-channel median filter with a square window of size (2*radius+1)².
///
/// Uses edge-clamped boundary handling so pixels near the border still
/// get a full neighbourhood sample.
fn median_filter(rgba: &RgbaImage, w: u32, h: u32, radius: u32) -> RgbaImage {
    let r = radius as i32;
    let window_size = ((2 * r + 1) * (2 * r + 1)) as usize;
    let median_idx = window_size / 2;

    let mut out = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(w, h);

    // Pre-allocate buffers for each channel
    let mut buf_r = vec![0u8; window_size];
    let mut buf_g = vec![0u8; window_size];
    let mut buf_b = vec![0u8; window_size];

    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut idx = 0;

            for dy in -r..=r {
                for dx in -r..=r {
                    let nx = (x + dx).clamp(0, w as i32 - 1) as u32;
                    let ny = (y + dy).clamp(0, h as i32 - 1) as u32;
                    let p = rgba.get_pixel(nx, ny);
                    buf_r[idx] = p[0];
                    buf_g[idx] = p[1];
                    buf_b[idx] = p[2];
                    idx += 1;
                }
            }

            buf_r[..window_size].sort_unstable();
            buf_g[..window_size].sort_unstable();
            buf_b[..window_size].sort_unstable();

            let orig_alpha = rgba.get_pixel(x as u32, y as u32)[3];
            out.put_pixel(
                x as u32,
                y as u32,
                Rgba([buf_r[median_idx], buf_g[median_idx], buf_b[median_idx], orig_alpha]),
            );
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_image(w: u32, h: u32) -> RgbaImage {
        ImageBuffer::from_fn(w, h, |x, y| {
            Rgba([(x * 8) as u8, (y * 8) as u8, 128u8, 255u8])
        })
    }

    #[test]
    fn median_filter_preserves_dimensions_check() {
        let img = create_test_image(16, 16);
        let result = median_filter(&img, 16, 16, 2);
        assert_eq!(result.dimensions(), (16, 16));
    }

    #[test]
    fn median_filter_preserves_alpha_check() {
        let img = ImageBuffer::from_fn(8, 8, |_, _| Rgba([100u8, 150u8, 200u8, 42u8]));
        let result = median_filter(&img, 8, 8, 1);
        assert_eq!(result.get_pixel(4, 4)[3], 42);
    }

    #[test]
    fn morphological_sharpen_end_to_end_check() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("nebula.png");
        let output = dir.path().join("nebula_sharp.png");

        let img = create_test_image(32, 32);
        DynamicImage::ImageRgba8(img).save(&input).unwrap();

        morphological_sharpen(&input, &output, 2, 1.0).unwrap();

        assert!(output.exists());
        let result = image::open(&output).unwrap();
        assert_eq!(result.dimensions(), (32, 32));
    }

    #[test]
    fn sharpen_amount_zero_is_identity_check() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("flat.png");
        let output = dir.path().join("flat_out.png");

        // Uniform image: median = original, so any amount gives identity
        let img = ImageBuffer::from_fn(8, 8, |_, _| Rgba([100u8, 100u8, 100u8, 255u8]));
        DynamicImage::ImageRgba8(img).save(&input).unwrap();

        morphological_sharpen(&input, &output, 2, 0.0).unwrap();

        let result = image::open(&output).unwrap().to_rgba8();
        let p = result.get_pixel(4, 4);
        assert_eq!(p[0], 100);
        assert_eq!(p[1], 100);
        assert_eq!(p[2], 100);
    }

    #[test]
    fn sharpen_fails_on_missing_input_check() {
        let dir = tempfile::tempdir().unwrap();
        let result = morphological_sharpen(
            &dir.path().join("nope.png"),
            &dir.path().join("out.png"),
            2,
            1.0,
        );
        assert!(result.is_err());
    }
}
