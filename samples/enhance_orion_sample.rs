use std::path::Path;

use astroeyes::enhancements::upscale_image;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = Path::new("./images/orion_nebula.jpg");
    let output_dir = Path::new("./enhanced_images");
    std::fs::create_dir_all(output_dir)?;
    let output = output_dir.join("orion_nebula_enhanced.jpg");

    println!("Upscaling {} (2x Lanczos3 + unsharp mask) ...", input.display());

    upscale_image(input, &output, 2)?;

    println!("Done! Enhanced image saved to {}", output.display());
    Ok(())
}
