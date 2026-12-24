//! Images needed by themes (`nakar image NAME [args...]`).

mod card;
mod color;
mod ops;
mod portrait;

use std::path::Path;

use image::{DynamicImage, ImageDecoder, ImageReader, Limits};

/// Sensible image size limit to avoid excessive memory usage.
pub(crate) const MAX_SIDE: u32 = 16_384;
pub(crate) const MAX_MEMORY_BYTES: u64 = 512 * 1024 * 1024;

/// `right`: rotates the photo per its EXIF orientation (phone photos), just as OpenCV did for portraits.
pub(crate) fn open_image(path: &Path, right: bool) -> Option<DynamicImage> {
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_MEMORY_BYTES);
    reader.limits(limits);
    let mut photo = reader.into_decoder().ok()?;
    let turn = photo.orientation().ok();
    let mut image = DynamicImage::from_decoder(photo).ok()?;
    if let Some(turn) = turn.filter(|_| right) {
        image.apply_orientation(turn);
    }
    Some(image)
}

/// Entry point for `nakar image NAME [args...]`.
pub fn main(args: &[String]) -> i32 {
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("color") => color::main(rest),
        Some("portrait") => portrait::main(rest),
        Some("card") => card::main(rest),
        _ => {
            eprintln!("Usage: nakar image card | portrait | color");
            2
        }
    }
}
