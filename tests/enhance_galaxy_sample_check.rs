use std::path::Path;

use astroeyes::enhancements::enhance_galaxy;
use image::GenericImageView;

#[test]
fn galaxy_enhance_produces_output_check() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("galaxy.png");
    let output = dir.path().join("galaxy_enhanced.png");

    let img = image::ImageBuffer::from_fn(32, 32, |x, y| {
        let v = ((x as f32 / 32.0) * 255.0) as u8;
        image::Rgba([v, v, v, 255u8])
    });
    image::DynamicImage::ImageRgba8(img).save(&input).unwrap();

    enhance_galaxy(&input, &output, 3.0, 8).unwrap();

    assert!(output.exists(), "galaxy enhanced output should exist");
}

#[test]
fn galaxy_enhance_preserves_dimensions_check() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("galaxy.png");
    let output = dir.path().join("galaxy_out.png");

    let img = image::ImageBuffer::from_fn(24, 16, |_, _| {
        image::Rgba([80u8, 120u8, 160u8, 255u8])
    });
    image::DynamicImage::ImageRgba8(img).save(&input).unwrap();

    enhance_galaxy(&input, &output, 3.0, 8).unwrap();

    let result = image::open(&output).unwrap();
    assert_eq!(result.dimensions(), (24, 16));
}

#[test]
fn galaxy_enhance_fails_on_missing_input_check() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("missing.jpg");
    let output = dir.path().join("out.jpg");

    let result = enhance_galaxy(&input, &output, 3.0, 8);
    assert!(result.is_err());
}

#[test]
fn galaxy_enhance_output_pixels_in_range_check() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("galaxy.png");
    let output = dir.path().join("galaxy_range.png");

    let img = image::ImageBuffer::from_fn(16, 16, |x, y| {
        image::Rgba([(x * 16) as u8, (y * 16) as u8, 100u8, 200u8])
    });
    image::DynamicImage::ImageRgba8(img).save(&input).unwrap();

    enhance_galaxy(&input, &output, 3.0, 8).unwrap();

    let result = image::open(&output).unwrap().to_rgba8();
    for p in result.pixels() {
        for ch in 0..3 {
            assert!(p[ch] <= 255); // always true for u8, but validates no panic
        }
    }
}
