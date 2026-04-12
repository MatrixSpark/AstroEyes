use std::path::Path;

use astroeyes::enhancements::enhance_galaxy;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = Path::new("./images/ngc2275_galaxy.jpg");
    let output_dir = Path::new("./enhanced_images");
    std::fs::create_dir_all(output_dir)?;
    let output = output_dir.join("ngc2275_galaxy_enhanced.jpg");

    println!(
        "Enhancing {} (adaptive contrast + asinh stretch) ...",
        input.display()
    );

    // clip_limit=3.0, tile_size=16 — good defaults for spiral galaxies
    enhance_galaxy(input, &output, 3.0, 16)?;

    println!("Done! Enhanced image saved to {}", output.display());
    Ok(())
}
