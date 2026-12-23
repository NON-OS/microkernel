// NONOS Operating System (AGPL-3.0-or-later)
//! A rail bar given more than a full share stays inside its track, and a
//! stat line with a short figure still shows its key.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::set_scale;

use crate::rail_text::{bar, stat};
use crate::strip_boxes::serial;

const W: u32 = 300;
const H: u32 = 60;

fn painted(f: impl Fn(&mut PaintBuffer)) -> Vec<(u32, u32)> {
    let mut px = vec![0u32; (W * H) as usize];
    f(&mut PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H });
    let at = |n: usize| (n as u32 % W, n as u32 / W);
    px.iter().enumerate().filter(|(_, &p)| p != 0).map(|(n, _)| at(n)).collect()
}

#[test]
fn a_bar_past_a_full_share_stays_in_its_track() {
    let _g = serial();
    set_scale(4);
    let full = painted(|fb| bar(fb, 10, 0, 50, 100));
    let over = painted(|fb| bar(fb, 10, 0, 50, 150));
    assert!(over.iter().all(|&(x, _)| (10..60).contains(&x)), "the bar left its track");
    assert_eq!(over, full, "past 100 the bar is full, no more");
}

#[test]
fn a_short_figure_leaves_its_key_room() {
    let _g = serial();
    set_scale(4);
    let px = painted(|fb| {
        stat(fb, 0, 0, 200, "cpu", "1");
    });
    assert!(px.iter().any(|&(x, _)| x < 60), "the key is drawn at the left");
}
