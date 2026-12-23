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

//! The Appearance step shows the wallpapers of the image itself.

use nonos_brand::pictures::is_pinned;
use nonos_brand::screen::art::WORK;
use nonos_brand::screen::picture::SIZE;
use nonos_policy_proto::wallpaper_labels::WALLPAPER_LABELS;
use nonos_toolkit::image::jpeg::decode_jpeg_argb8888;
use nonos_wallpapers::PINS;
use setup_screen_proofs::render::layout::layout;
use setup_screen_proofs::render::previews::Previews;
use setup_screen_proofs::render::theme::RULE;
use setup_screen_proofs::server::order::APPEARANCE;

use crate::picture::{small, wallpaper};
use crate::steps::frame;

/// Every wallpaper is read by the pin its label stands beside, and is of the
/// size a preview is made from.
#[test]
fn every_label_has_a_wallpaper_that_shows() {
    assert_eq!(PINS.len(), WALLPAPER_LABELS.len());
    for (i, pin) in PINS.iter().enumerate() {
        let mut file = wallpaper(i);
        assert!(is_pinned(pin, &file), "wallpaper {i}");
        file[1000] ^= 1;
        assert!(!is_pinned(pin, &file), "wallpaper {i} with one bit changed");
        file.truncate(1000);
        assert!(!is_pinned(pin, &file), "the start of wallpaper {i}");
    }
}

/// The pixels of the preview of `sel` with `held` in memory.
fn shown(sel: u8, held: &[(u8, Option<Vec<u32>>)]) -> Vec<u32> {
    let shot = frame(APPEARANCE, 1920, 1080, |c| {
        c.wall_sel = sel;
        for (i, px) in held {
            c.previews.hold(*i, px.clone(), sel);
        }
    });
    let l = layout(1920, 1080);
    let (x, y) = (l.col_x + l.px(524), l.body_y);
    (y..y + 480)
        .flat_map(|y| {
            let at = (y * shot.w + x) as usize;
            shot.px[at..at + 860].to_vec()
        })
        .collect()
}

#[test]
fn the_preview_is_the_highlighted_wallpaper() {
    let held = [(0, Some(small(0))), (1, Some(small(1)))];
    let (first, second) = (shown(0, &held), shown(1, &held));
    assert_ne!(first, second);
    assert_eq!(first, shown(0, &held[..1]));
    assert_eq!(second, shown(1, &held[1..]));
    assert!(!first.contains(&RULE), "the plain box is covered");
}

/// Each quarter of the small picture is as light as that of the wallpaper.
#[test]
fn the_small_picture_is_the_whole_wallpaper() {
    let mean = |px: &[u32], w: usize, h: usize, right: bool, low: bool| {
        let (x0, y0) = (usize::from(right) * w / 2, usize::from(low) * h / 2);
        let sum: u64 = (y0..y0 + h / 2)
            .flat_map(|y| px[y * w + x0..y * w + x0 + w / 2].iter())
            .map(|p| u64::from((p >> 8) & 0xFF))
            .sum();
        sum as f64 / (w * h / 4) as f64
    };
    for i in 0..PINS.len() {
        let mut full = vec![0; WORK];
        decode_jpeg_argb8888(&wallpaper(i), &mut full).expect("it decodes");
        let (small, (w, h)) = (small(i), (SIZE.0 as usize, SIZE.1 as usize));
        for (right, low) in [(false, false), (true, false), (false, true), (true, true)] {
            let (a, b) = (mean(&full, 2 * w, 2 * h, right, low), mean(&small, w, h, right, low));
            assert!((a - b).abs() < 1.0, "wallpaper {i}, {right} {low}: {a:.1} {b:.1}");
        }
    }
}

/// Until it is read the box is plain, and a store without it says so.
#[test]
fn a_wallpaper_that_cannot_be_read_leaves_a_plain_box() {
    assert!(shown(0, &[]).iter().all(|&p| p == RULE));
    assert!(shown(1, &[(0, Some(small(0)))]).iter().all(|&p| p == RULE), "not another's picture");
    let refused = shown(0, &[(0, None)]);
    let text = refused.iter().filter(|&&p| p != RULE).count();
    assert!(text > 500 && text * 4 < refused.len(), "it says why: {text}");
}

/// The one highlighted is read first, then its neighbours, and never more
/// than four are held.
#[test]
fn the_highlighted_wallpaper_is_read_first() {
    let mut p = Previews::default();
    let last = WALLPAPER_LABELS.len() as u8 - 1;
    for sel in (0..=last).chain((0..last).rev()) {
        for turn in 0..4 {
            let Some(i) = p.wanted(sel) else { break };
            assert!(i == sel || p.get(sel).is_some(), "{sel}: {i} before it");
            assert!(i.abs_diff(sel) <= 1 && i <= last);
            assert!(turn < 3, "{sel}: it is never done");
            p.hold(i, Some(vec![]), sel);
            assert!((0..=last).filter(|&i| p.get(i).is_some()).count() <= 4);
        }
        assert!(p.wanted(sel).is_none() && p.get(sel).is_some());
    }
}
