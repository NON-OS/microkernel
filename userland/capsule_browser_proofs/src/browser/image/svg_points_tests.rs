// NONOS Operating System (AGPL-3.0-or-later)
//! A stroked SVG element of a million points (NKA-2026-104): a 4 MiB
//! polyline, with miter and with wide round joins, decodes holding at
//! most the points it carries and the capped pieces of a stroke, not the
//! hundreds of MiB a piece for every vertex held; an ordinary stroke still
//! paints.

use super::svg::decode_svg;
use crate::peak::peak_of;

const MIB: usize = 1 << 20;

fn polyline(join: &str, width: u32) -> String {
    let head = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 9 9'><polyline fill='none' stroke='red' stroke-width='{width}' stroke-linejoin='{join}' points='");
    let mut s = head;
    while s.len() < (4 << 20) - 64 {
        s.push_str("0 0 9 9 ");
    }
    s.push_str("'/></svg>");
    s
}

#[test]
fn a_million_point_stroke_decodes_within_its_points_and_capped_pieces() {
    for (join, width) in [("miter", 1), ("round", 40)] {
        let svg = polyline(join, width);
        let mut done = false;
        let peak = peak_of(|| done = decode_svg(svg.as_bytes(), (256, 256)).is_some());
        assert!(done, "{join}");
        assert!(peak < 64 * MIB, "{join}: {} MiB held at once", peak / MIB);
    }
}

#[test]
fn an_ordinary_stroke_still_paints() {
    let svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'>\
               <polyline fill='none' stroke='#ff0000' stroke-width='8' points='0 32 64 32'/></svg>";
    let d = decode_svg(svg.as_bytes(), (64, 64)).expect("decoded");
    assert_eq!(d.px[32 * 64 + 32] & 0x00ff_ffff, 0x00ff_0000);
}
