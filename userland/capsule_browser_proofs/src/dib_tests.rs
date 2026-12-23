// NONOS Operating System (AGPL-3.0-or-later)
//! An icon DIB's palette index takes only its own bits, an index past the
//! palette takes the last color, and the AND mask rows run bottom-up as the
//! color rows do.

use crate::browser::image::ico_dib::decode_dib;

/* A BITMAPINFOHEADER for a w x h icon at bpp, with `colors` palette entries
 * named, followed by `rest`. */
fn dib(w: u32, h: u32, bpp: u16, colors: u32, rest: &[u8]) -> Vec<u8> {
    let mut d = Vec::new();
    d.extend(40u32.to_le_bytes());
    d.extend(w.to_le_bytes());
    d.extend((2 * h).to_le_bytes());
    d.extend(1u16.to_le_bytes());
    d.extend(bpp.to_le_bytes());
    d.extend([0u8; 12]);
    d.extend([0u8; 4]);
    d.extend(colors.to_le_bytes());
    d.extend([0u8; 4]);
    d.extend(rest);
    d
}

const BLACK: [u8; 4] = [0, 0, 0, 0];
const RED: [u8; 4] = [0, 0, 0xff, 0];

#[test]
fn a_one_bit_index_reads_one_bit() {
    let rest = [BLACK, RED, [0b1000_0000, 0, 0, 0], [0; 4]].concat();
    let img = decode_dib(&dib(2, 1, 1, 2, &rest)).expect("decodes");
    assert_eq!(img.px, [0xffff_0000, 0xff00_0000]);
}

#[test]
fn an_index_past_the_palette_takes_its_last_color() {
    let rest = [BLACK, RED, [0xf0, 0, 0, 0], [0; 4]].concat();
    let img = decode_dib(&dib(1, 1, 4, 2, &rest)).expect("decodes");
    assert_eq!(img.px, [0xffff_0000]);
}

#[test]
fn the_mask_rows_run_bottom_up() {
    /* Bottom row blue and masked out, top row red and kept. */
    let rest = [[0xff, 0, 0, 0], [0, 0, 0xff, 0], [0x80, 0, 0, 0], [0; 4]].concat();
    let img = decode_dib(&dib(1, 2, 24, 0, &rest)).expect("decodes");
    assert_eq!(img.px, [0xffff_0000, 0]);
}
