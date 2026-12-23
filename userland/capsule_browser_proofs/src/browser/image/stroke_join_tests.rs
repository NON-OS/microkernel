// NONOS Operating System (AGPL-3.0-or-later)
//! A thick polyline's inner corner is joined from the segments on either
//! side of it, so a mitre covers the outer corner a bevel cuts.

use super::svg::decode_svg;

fn alpha(join: &str, x: u32, y: u32) -> u32 {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\">\
         <polyline points=\"1,1 8,1 8,8\" fill=\"none\" stroke=\"#f00\" stroke-width=\"2\" \
         stroke-linejoin=\"{join}\"/></svg>"
    );
    let img = decode_svg(svg.as_bytes(), (10, 10)).expect("decodes");
    img.px[(y * img.w + x) as usize] >> 24
}

#[test]
fn a_mitre_covers_the_outer_corner() {
    assert_eq!(alpha("miter", 8, 0), 0xff, "the mitre's corner square");
    assert!(alpha("bevel", 8, 0) < 0xff, "a bevel cuts it");
}
