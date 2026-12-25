use crate::image::types::{DecodeError, ImageSize};

use super::adam7::{pass_size, ADAM7, PLAIN};
use super::chunks::gather;
use super::header::{parse_header, Header};
use super::idat::IdatBytes;
use super::inflate::{inflate_zlib, Sink};
use super::palette::Palette;
use super::rows::Rows;

/* Decode a PNG of any standard color type and bit depth, plain or Adam7
 * interlaced, into ARGB8888. `out` must hold at least width*height pixels.
 * The compressed data is read in place from its IDAT chunks and inflated
 * through a 32 KiB window one scanline at a time, so beyond `out` the
 * decoder holds two rows and the window, never the whole inflated image.
 * 16-bit samples keep their high byte; tRNS makes palette entries, or the
 * one keyed grey or RGB value, transparent. Image data too short for the
 * header's size is refused as truncated before any row is held. */
pub fn decode_png_argb8888(input: &[u8], out: &mut [u32]) -> Result<ImageSize, DecodeError> {
    let h = parse_header(input)?;
    let w = h.size.width as usize;
    let ht = h.size.height as usize;
    if w.saturating_mul(ht) > out.len() {
        return Err(DecodeError::OutputTooSmall);
    }
    let chunks = gather(input)?;
    if chunks.idat_at == 0 {
        return Err(DecodeError::Unsupported);
    }
    if raw_len(&h) / MAX_INFLATE > chunks.idat_len {
        return Err(DecodeError::Truncated);
    }
    let pal = Palette::new(&h, chunks.plte, chunks.trns);
    let mut rows = Rows::new(&h, pal, out)?;
    inflate_zlib(IdatBytes::new(input, chunks.idat_at)?, &mut rows)?;
    if !rows.done() {
        return Err(DecodeError::Truncated);
    }
    Ok(h.size)
}

/* The most bytes deflate can inflate from one byte of its stream: a copy of
 * 258 bytes coded in two bits, a one-bit length and a one-bit distance. */
const MAX_INFLATE: usize = 1032;

/* Filtered scanline bytes the whole image takes, every pass of it. A stream
 * too short to inflate to them is cut short, and is refused before the
 * scanlines are reserved, so a few bytes of header can never ask the heap
 * for rows the file cannot fill. */
fn raw_len(h: &Header) -> usize {
    let passes: &[[usize; 4]] = if h.interlaced { &ADAM7 } else { &PLAIN };
    let (w, ht) = (h.size.width as usize, h.size.height as usize);
    passes.iter().fold(0usize, |sum, &p| {
        let (cols, rows) = pass_size(p, w, ht);
        match cols {
            0 => sum,
            _ => sum.saturating_add(rows.saturating_mul(h.row_bytes(cols) + 1)),
        }
    })
}
