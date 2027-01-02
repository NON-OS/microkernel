// NONOS Operating System (AGPL-3.0-or-later)
//! The image where the kernel links it: text from 0x4008_0000, read-only data
//! to 0x4028_0000, writable data from the next 2 MiB. A test may place it
//! elsewhere before it builds the tables, as an Apple loader does.

use std::sync::OnceLock;

pub const TEXT: (u64, u64) = (0x4008_0000, 0x4018_0000);
pub const IMAGE: (u64, u64) = (0x4008_0000, 0x4028_0000);

static PLACED: OnceLock<((u64, u64), (u64, u64))> = OnceLock::new();

/// Text and image, `[start, end)` each.
pub fn place_image(text: (u64, u64), image: (u64, u64)) {
    PLACED.set((text, image)).expect("placed once, before the tables are built");
}

pub(super) fn image_bounds() -> (u64, u64) {
    PLACED.get().map_or(IMAGE, |p| p.1)
}

pub(super) fn text_bounds() -> (u64, u64) {
    PLACED.get().map_or(TEXT, |p| p.0)
}
