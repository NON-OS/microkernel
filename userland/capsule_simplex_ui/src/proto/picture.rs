// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A picture's inline preview, decoded. The data URI comes from the other
//! side, so it is held at each step: at most PREVIEW_MAX bytes, PNG or JPEG
//! alone, base64 read strictly, the size read from the header and held to
//! MAX_SIDE and MAX_PIXELS before anything is allocated, and the toolkit's
//! decoder then writes into exactly that. A picture it cannot read is said
//! in words; nothing it holds makes the window stop.

use alloc::vec;
use alloc::vec::Vec;

use nonos_toolkit::image::jpeg::{decode_jpeg_argb8888, parse_jpeg_header};
use nonos_toolkit::image::png::decoder::decode_png_argb8888;
use nonos_toolkit::image::png::png_dimensions;
use nonos_toolkit::image::types::ImageSize;

/// The longest data URI read, in bytes.
pub const PREVIEW_MAX: usize = 64 * 1024;
/// The widest and tallest preview decoded, in pixels.
pub const MAX_SIDE: u32 = 1024;
/// The most pixels a preview may hold: a megabyte of colour.
pub const MAX_PIXELS: usize = 256 * 1024;

pub const TOO_LARGE: &str = "picture too large to show";
pub const UNREADABLE: &str = "the picture could not be read";

/// A preview: its pixels, row after row, in R, G, B, A bytes; or why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picture {
    Shown { w: u32, h: u32, rgba: Vec<u8> },
    Refused(&'static str),
}

fn sextet(c: u8) -> Option<u32> {
    Some(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    } as u32)
}

/// Standard base64 with `=` padding, read strictly: anything else is None.
pub fn base64(text: &str) -> Option<Vec<u8>> {
    let b = text.as_bytes();
    if !b.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 4 * 3);
    for (i, quad) in b.chunks(4).enumerate() {
        let last = i == b.len() / 4 - 1;
        let pad = quad.iter().rev().take_while(|&&c| c == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return None;
        }
        let mut n = 0u32;
        for &c in &quad[..4 - pad] {
            n = n << 6 | sextet(c)?;
        }
        n <<= 6 * pad as u32;
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }
    Some(out)
}

/// The size a `w` x `h` picture is drawn at within `max_w` x `max_h`: its
/// own size, or smaller with its shape kept; never larger, never zero.
pub fn fit(w: u32, h: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let (w, h, max_w, max_h) =
        (w.max(1) as u64, h.max(1) as u64, max_w.max(1) as u64, max_h.max(1) as u64);
    let (fw, fh) =
        if w * max_h > h * max_w { (max_w, h * max_w / w) } else { (w * max_h / h, max_h) };
    let (fw, fh) = if fw >= w { (w, h) } else { (fw, fh) };
    (fw.max(1) as u32, fh.max(1) as u32)
}

fn fits(size: ImageSize) -> bool {
    let (w, h) = (size.width, size.height);
    w > 0 && h > 0 && w <= MAX_SIDE && h <= MAX_SIDE && (w as usize) * (h as usize) <= MAX_PIXELS
}

/// The preview a data URI shows.
pub fn picture(uri: &str) -> Picture {
    if uri.len() > PREVIEW_MAX {
        return Picture::Refused(TOO_LARGE);
    }
    let (png, body) = match (
        uri.strip_prefix("data:image/png;base64,"),
        uri.strip_prefix("data:image/jpg;base64,"),
    ) {
        (Some(b), _) => (true, b),
        (_, Some(b)) => (false, b),
        _ => return Picture::Refused(UNREADABLE),
    };
    let Some(bytes) = base64(body) else { return Picture::Refused(UNREADABLE) };
    let size = match png {
        true => png_dimensions(&bytes),
        false => parse_jpeg_header(&bytes).map(|(s, _)| s),
    };
    let Ok(size) = size else { return Picture::Refused(UNREADABLE) };
    if !fits(size) {
        return Picture::Refused(TOO_LARGE);
    }
    let mut out = vec![0u32; size.width as usize * size.height as usize];
    let got = match png {
        true => decode_png_argb8888(&bytes, &mut out),
        false => decode_jpeg_argb8888(&bytes, &mut out),
    };
    if got.is_err() {
        return Picture::Refused(UNREADABLE);
    }
    let rgba = out
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8])
        .collect();
    Picture::Shown { w: size.width, h: size.height, rgba }
}
