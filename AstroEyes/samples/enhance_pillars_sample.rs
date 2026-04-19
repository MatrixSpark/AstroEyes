use std::path::Path;

use astroeyes::enhancements::morphological_sharpen;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = Path::new("./images/pillars_of_creation_2015.jpg");
    let output_dir = Path::new("./enhanced_images");
    std::fs::create_dir_all(output_dir)?;
    let output = output_dir.join("pillars_of_creation_enhanced.jpg");

    println!(
        "Sharpening {} (morphological median-unsharp mask) ...",
        input.display()
    );

    // radius=3, amount=1.2 — tuned for structured nebulae with hard edges
    morphological_sharpen(input, &output, 3, 1.2)?;

    println!("Done! Sharpened image saved to {}", output.display());
    Ok(())
}
