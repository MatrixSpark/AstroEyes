use std::path::Path;

use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba, RgbaImage};

use super::e1Error;

/// Enhance a galaxy image using adaptive contrast stretching.
///
/// This enhancer is designed for extended objects like NGC 2275 where faint
/// spiral arms and low-surface-brightness features need to be revealed
/// without saturating the bright galactic core.
///
/// The algorithm:
/// 1. Converts to luminance and computes local mean/std in a sliding window.
/// 2. Applies contrast-limited adaptive enhancement (CLAHE-style) per pixel.
/// 3. Stretches the result with an asinh (arcsinh) curve to compress the
///    dynamic range — standard practice in astronomical imaging.
/// 4. Maps the enhanced luminance back onto the original colour channels.
pub fn enhance_galaxy(
    input_path: &Path,
    output_path: &Path,
    clip_limit: f32,
    tile_size: u32,
) -> Result<(), e1Error> {
    let img = image::open(input_path)?;
    let (w, h) = img.dimensions();
    let rgba = img.to_rgba8();

    // --- 1. Extract luminance channel ---
    let lum = luminance_channel(&rgba, w, h);

    // --- 2. Adaptive local contrast enhancement ---
    let enhanced_lum = adaptive_contrast(&lum, w, h, tile_size, clip_limit);

    // --- 3. Asinh stretch for astronomical dynamic-range compression ---
    let stretched = asinh_stretch(&enhanced_lum, w, h);

    // --- 4. Re-apply colour via luminance ratio ---
    let output = recolour(&rgba, &lum, &stretched, w, h);

    DynamicImage::ImageRgba8(output).save(output_path)?;

    Ok(())
}

/// Enhance all galaxy-like images in a directory.
///
/// Output files receive a `_galaxy_enhanced` suffix.
pub fn enhance_galaxy_directory(
    input_dir: &Path,
    output_dir: &Path,
    clip_limit: f32,
    tile_size: u32,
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

        if stem.ends_with("_enhanced") || stem.ends_with("_galaxy_enhanced") {
            continue;
        }

        let output_name = format!("{stem}_galaxy_enhanced.{ext}");
        let output_path = output_dir.join(&output_name);

        if output_path.exists() {
            continue;
        }

        match enhance_galaxy(&path, &output_path, clip_limit, tile_size) {
            Ok(()) => {
                tracing::info!("Galaxy-enhanced: {stem} -> {output_name}");
                count += 1;
            }
            Err(e) => {
                tracing::error!("Failed to galaxy-enhance {stem}: {e}");
            }
        }
    }

    Ok(count)
}

/// Extract a floating-point luminance image (0.0–255.0) from RGBA.
fn luminance_channel(rgba: &RgbaImage, w: u32, h: u32) -> Vec<f32> {
    let mut lum = vec![0.0f32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let p = rgba.get_pixel(x, y);
            // ITU-R BT.601 luminance weights
            lum[(y * w + x) as usize] =
                0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
        }
    }
    lum
}

/// CLAHE-style adaptive contrast enhancement on a luminance buffer.
///
/// For each pixel, compute mean and stddev in a `tile_size × tile_size`
/// neighbourhood, then remap the pixel to enhance local contrast while
/// clamping the gain to `clip_limit` to prevent noise amplification.
fn adaptive_contrast(
    lum: &[f32],
    w: u32,
    h: u32,
    tile_size: u32,
    clip_limit: f32,
) -> Vec<f32> {
    let half = (tile_size / 2) as i32;
    let mut out = vec![0.0f32; lum.len()];

    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut sum = 0.0f32;
            let mut sum_sq = 0.0f32;
            let mut n = 0u32;

            for dy in -half..=half {
                for dx in -half..=half {
                    let nx = (x + dx).clamp(0, w as i32 - 1) as u32;
                    let ny = (y + dy).clamp(0, h as i32 - 1) as u32;
                    let v = lum[(ny * w + nx) as usize];
                    sum += v;
                    sum_sq += v * v;
                    n += 1;
                }
            }

            let mean = sum / n as f32;
            let variance = (sum_sq / n as f32 - mean * mean).max(0.0);
            let std = variance.sqrt().max(1.0); // avoid division by zero

            let idx = (y as u32 * w + x as u32) as usize;
            let pixel = lum[idx];

            // Local contrast gain, clamped to clip_limit
            let gain = (clip_limit * 40.0 / std).min(clip_limit);
            let enhanced = mean + gain * (pixel - mean);

            out[idx] = enhanced.clamp(0.0, 255.0);
        }
    }

    out
}

/// Asinh (inverse hyperbolic sine) stretch — maps a wide dynamic range
/// into a displayable range while preserving faint detail.
///
/// This is the same family of stretch used by professional sky surveys
/// (SDSS, etc.) to display astronomical images.
fn asinh_stretch(lum: &[f32], w: u32, h: u32) -> Vec<f32> {
    // Find the median-ish value for the black point (use the 5th percentile)
    let mut sorted: Vec<f32> = lum.to_vec();
    sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let black = sorted[(sorted.len() as f32 * 0.05) as usize];
    let peak = sorted[(sorted.len() as f32 * 0.995) as usize].max(black + 1.0);

    let softening = 0.02; // controls how aggressive the stretch is

    let mut out = vec![0.0f32; (w * h) as usize];
    for (i, &v) in lum.iter().enumerate() {
        let normalised = ((v - black) / (peak - black)).clamp(0.0, 1.0);
        let stretched = (normalised / softening).asinh() / (1.0 / softening).asinh();
        out[i] = (stretched * 255.0).clamp(0.0, 255.0);
    }

    out
}

/// Map enhanced luminance back onto original colour channels.
///
/// Preserves hue and saturation by scaling each RGB channel by the
/// ratio of new luminance to original luminance.
fn recolour(
    rgba: &RgbaImage,
    orig_lum: &[f32],
    new_lum: &[f32],
    w: u32,
    h: u32,
) -> RgbaImage {
    let mut out = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(w, h);

    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            let p = rgba.get_pixel(x, y);
            let old_l = orig_lum[idx].max(1.0);
            let new_l = new_lum[idx];
            let ratio = new_l / old_l;

            let r = (p[0] as f32 * ratio).clamp(0.0, 255.0) as u8;
            let g = (p[1] as f32 * ratio).clamp(0.0, 255.0) as u8;
            let b = (p[2] as f32 * ratio).clamp(0.0, 255.0) as u8;

            out.put_pixel(x, y, Rgba([r, g, b, p[3]]));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    fn create_gradient_image(w: u32, h: u32) -> RgbaImage {
        ImageBuffer::from_fn(w, h, |x, y| {
            let v = ((x as f32 / w as f32) * 255.0) as u8;
            Rgba([v, v, v, 255])
        })
    }

    #[test]
    fn luminance_channel_correct_size() {
        let img = create_gradient_image(16, 16);
        let lum = luminance_channel(&img, 16, 16);
        assert_eq!(lum.len(), 256);
    }

    #[test]
    fn adaptive_contrast_preserves_size() {
        let img = create_gradient_image(16, 16);
        let lum = luminance_channel(&img, 16, 16);
        let enhanced = adaptive_contrast(&lum, 16, 16, 8, 3.0);
        assert_eq!(enhanced.len(), 256);
    }

    #[test]
    fn asinh_stretch_output_range() {
        let img = create_gradient_image(32, 32);
        let lum = luminance_channel(&img, 32, 32);
        let stretched = asinh_stretch(&lum, 32, 32);
        for v in &stretched {
            assert!(*v >= 0.0 && *v <= 255.0, "value {v} out of range");
        }
    }

    #[test]
    fn recolour_preserves_alpha() {
        let img = ImageBuffer::from_fn(4, 4, |_, _| Rgba([100, 150, 200, 42]));
        let lum = luminance_channel(&img, 4, 4);
        let new_lum = lum.clone();
        let result = recolour(&img, &lum, &new_lum, 4, 4);
        assert_eq!(result.get_pixel(2, 2)[3], 42);
    }

    #[test]
    fn enhance_galaxy_end_to_end() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("galaxy.png");
        let output = dir.path().join("galaxy_out.png");

        let img = create_gradient_image(32, 32);
        DynamicImage::ImageRgba8(img).save(&input).unwrap();

        enhance_galaxy(&input, &output, 3.0, 8).unwrap();
        assert!(output.exists());

        let result = image::open(&output).unwrap();
        assert_eq!(result.dimensions(), (32, 32));
    }
}
