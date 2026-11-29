// NONOS Operating System (AGPL-3.0-or-later)
//! Path data after a closepath. `Z` reads nothing, so a number after it used
//! to leave the parser on `Z` forever: one SVG on a page hung the browser.

use std::sync::mpsc;
use std::time::Duration;

use super::svg::{decode_svg, is_svg};

fn decodes_in_time(svg: &'static str) -> bool {
    assert!(is_svg(svg.as_bytes()));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(decode_svg(svg.as_bytes(), (64, 64)).is_some());
    });
    rx.recv_timeout(Duration::from_secs(10)).expect("decode_svg did not return in 10 s")
}

#[test]
fn a_number_after_closepath_ends_the_path() {
    assert!(decodes_in_time(concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\">",
        "<path d=\"M1 1 L9 1 L9 9 Z 5\"/></svg>"
    )));
}

#[test]
fn a_new_subpath_after_closepath_still_draws() {
    assert!(decodes_in_time(concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\">",
        "<path d=\"M1 1 L9 1 L9 9 Z M2 2 L8 2 L8 8 z\"/></svg>"
    )));
}

/// A rectangle as large as the image, used ten times by a group that is
/// used ten times, seven levels deep: within the tag budget, ten million
/// fills of the whole canvas.
fn fanned_out() -> String {
    let mut s = String::from(concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\"><defs>",
        "<rect id=\"l0\" width=\"100\" height=\"100\" fill=\"#f00\"/>"
    ));
    for l in 1..8 {
        s.push_str(&format!("<g id=\"l{l}\">"));
        for _ in 0..10 {
            s.push_str(&format!("<use href=\"#l{}\"/>", l - 1));
        }
        s.push_str("</g>");
    }
    s.push_str("</defs><use href=\"#l7\"/></svg>");
    s
}

#[test]
fn references_fanned_out_over_the_whole_canvas_end_in_time() {
    let svg = fanned_out();
    assert!(svg.len() < 2048);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(decode_svg(svg.as_bytes(), (256, 256)).map(|d| d.px[128 * 256 + 128]));
    });
    let centre = rx.recv_timeout(Duration::from_secs(10)).expect("decode_svg did not return in 10 s");
    // The first fills were paid for: the canvas is red.
    assert_eq!(centre.map(|p| p & 0x00ff_ffff), Some(0x00ff_0000));
}
