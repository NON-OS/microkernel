// NONOS Operating System (AGPL-3.0-or-later)
//! An icon directory entry's height is its own byte, the shortest directory
//! is one entry, and an SVG transform takes two arguments and chains.

use super::ico::{is_ico, pick};
use super::svg::decode_svg;

/* One entry of w x h, its 40-byte DIB right after the directory. */
fn icon(w: u8, h: u8) -> Vec<u8> {
    let mut d = vec![0, 0, 1, 0, 1, 0, w, h, 0, 0, 1, 0, 32, 0];
    d.extend(40u32.to_le_bytes());
    d.extend(22u32.to_le_bytes());
    let mut dib = vec![0u8; 40];
    dib[14] = 32;
    d.extend(dib);
    d
}

#[test]
fn an_entry_keeps_its_own_height() {
    let bytes = icon(16, 32);
    let (w, h, data) = pick(&bytes).expect("one entry");
    assert_eq!((w, h, data.len()), (16, 32, 40));
    assert!(is_ico(&bytes[..22]), "a directory of one entry");
    assert!(!is_ico(&bytes[..21]));
}

fn red_at(transform: &str, at: &[(u32, u32)], clear: &[(u32, u32)]) {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\">\
         <rect x=\"0\" y=\"0\" width=\"1\" height=\"1\" fill=\"#f00\" transform=\"{transform}\"/></svg>"
    );
    let img = decode_svg(svg.as_bytes(), (10, 10)).expect("decodes");
    let px = |(x, y): (u32, u32)| img.px[(y * img.w + x) as usize];
    for &p in at {
        assert_eq!(px(p) & 0xffffff, 0xff0000, "{transform}: {p:?} is red");
    }
    for &p in clear {
        assert_eq!(px(p) >> 24, 0, "{transform}: {p:?} is clear");
    }
}

#[test]
fn a_transform_takes_two_arguments_and_chains() {
    red_at("translate(4,6)", &[(4, 6)], &[(0, 0), (4, 0)]);
    red_at("translate(4)", &[(4, 0)], &[(0, 0)]);
    red_at("scale(3,2)", &[(2, 1)], &[(3, 0), (0, 2)]);
    red_at("translate(5) scale(2)", &[(6, 1)], &[(0, 0), (4, 0)]);
}
