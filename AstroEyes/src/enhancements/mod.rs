pub mod galaxy;
pub mod morphological;
pub mod upscaler;

pub use galaxy::{enhance_galaxy, enhance_galaxy_directory};
pub use morphological::{morphological_sharpen, morphological_sharpen_directory};
pub use upscaler::{enhance_directory, upscale_image, e1Error};
