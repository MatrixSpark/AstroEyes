use std::path::Path;

use astroeyes::enhancements::upscale_image;
use image::GenericImageView;

#[test]
fn upscale_sample_produces_output_check() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("test.png");
    let output = dir.path().join("test_enhanced.png");

    // Create a small test image
    let img = image::ImageBuffer::from_fn(16, 16, |x, y| {
        image::Rgba([(x * 16) as u8, (y * 16) as u8, 128u8, 255u8])
    });
    image::DynamicImage::ImageRgba8(img).save(&input).unwrap();

    upscale_image(&input, &output, 2).unwrap();

    assert!(output.exists(), "enhanced output file should exist");
}

#[test]
fn upscale_sample_doubles_dimensions_check() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("test.png");
    let output = dir.path().join("test_2x.png");

    let img = image::ImageBuffer::from_fn(20, 10, |_, _| {
        image::Rgba([100u8, 100u8, 100u8, 255u8])
    });
    image::DynamicImage::ImageRgba8(img).save(&input).unwrap();

    upscale_image(&input, &output, 2).unwrap();

    let result = image::open(&output).unwrap();
    assert_eq!(result.dimensions(), (40, 20));
}

#[test]
fn upscale_sample_fails_on_missing_input_check() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("nonexistent.jpg");
    let output = dir.path().join("out.jpg");

    let result = upscale_image(&input, &output, 2);
    assert!(result.is_err());
}
