// NONOS Operating System (AGPL-3.0-or-later)
//! A colour scan-out word for each pixel format the loader names: BGRX
//! and RGBX as before, and XRGB2101010 (an Apple panel at depth 30) packed
//! as m1n1 rgb2pixel_30 packs it, an 8-bit channel in its 10-bit field
//! top bits; a surface pixel (B,G,R,A) left as it is for BGRX, red and blue
//! exchanged for RGBX with its fourth byte kept, as before, and repacked to
//! the same word for XRGB2101010.

use crate::apple::packing::Packing;

/// m1n1 src/fb.c, rgb2pixel_30.
fn m1n1_30(r: u32, g: u32, b: u32) -> u32 {
    (b << 2) | (g << 12) | (r << 22)
}

#[test]
fn each_format_from_its_code() {
    assert_eq!(
        [0, 1, 2, 3, 4, 9].map(Packing::of),
        [
            Packing::Rgbx,
            Packing::Bgrx,
            Packing::Rgbx,
            Packing::Bgrx,
            Packing::Xrgb2101010,
            Packing::Rgbx,
        ]
    );
}

#[test]
fn colours_pack_as_each_panel_scans_them() {
    assert_eq!(Packing::Bgrx.pack(0x12_34_56), 0xff12_3456);
    assert_eq!(Packing::Rgbx.pack(0x12_34_56), 0xff56_3412);
    for rgb in [0u32, 0xff_ff_ff, 0x12_34_56, 0xff_00_00, 0x00_ff_00, 0x00_00_ff] {
        let (r, g, b) = (rgb >> 16, (rgb >> 8) & 0xff, rgb & 0xff);
        assert_eq!(Packing::Xrgb2101010.pack(rgb), m1n1_30(r, g, b), "{rgb:#08x}");
    }
    assert_eq!(
        Packing::Xrgb2101010.pack(0xff_ff_ff),
        0x3fcf_f3fc,
        "white: each field's top 8 bits"
    );
    assert_eq!(Packing::Xrgb2101010.pack(0x01ff_ffff), 0x3fcf_f3fc, "nothing above 24 bits counts");
}

#[test]
fn a_surface_pixel_is_repacked_as_before_or_to_ten_bits() {
    for p in [Packing::Bgrx, Packing::Rgbx, Packing::Xrgb2101010] {
        let mut px = [0x56, 0x34, 0x12, 0x99];
        p.repack_bgra(&mut px);
        let want = match p {
            Packing::Bgrx => [0x56, 0x34, 0x12, 0x99],
            Packing::Rgbx => [0x12, 0x34, 0x56, 0x99],
            Packing::Xrgb2101010 => p.pack(0x12_34_56).to_le_bytes(),
        };
        assert_eq!(px, want, "{p:?}");
    }
    let mut short = [1u8, 2, 3];
    Packing::Rgbx.repack_bgra(&mut short);
    assert_eq!(short, [1, 2, 3], "only a whole pixel is repacked");
}

#[test]
fn the_boot_log_names_each() {
    let names = [Packing::Bgrx, Packing::Rgbx, Packing::Xrgb2101010].map(Packing::name);
    assert_eq!(names, [b"BGRX".as_slice(), b"RGBX", b"XRGB2101010"]);
}
