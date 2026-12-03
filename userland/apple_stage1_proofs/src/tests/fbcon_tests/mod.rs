// NONOS Operating System (AGPL-3.0-or-later)
//! The stage's framebuffer console, drawing into a buffer here: a glyph
//! lands on exactly its pixels at twice the font's size in the panel's
//! white, text wraps and stops at the last row rather than run off the end,
//! numbers draw as the same digits would, a framebuffer of a depth not
//! drawn, or too small for the sizes given, is refused, and the bytes the
//! console says it drew cover every pixel it touched and stay inside the
//! framebuffer.

use crate::fbcon::*;
use crate::sys::boot_log::glyph;

const W: usize = 8 * CELL_W;
const H: usize = 2 * CELL_H;
const STRIDE: usize = W + 4;

fn fb() -> Vec<u32> {
    vec![0u32; STRIDE * H]
}

mod drawing;
mod refusals;
