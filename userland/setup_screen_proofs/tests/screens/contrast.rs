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

//! Every letter on the real frames, picture and all, stands at least 4.5:1
//! from what is behind it.

use nonos_brand::pictures::behind;
use setup_screen_proofs::render::art::ground;
use setup_screen_proofs::render::layout::layout;
use setup_screen_proofs::render::theme::{ACCENT, BAR, DIM, FG, HINT, ON_BAR, REFUSED};
use setup_screen_proofs::server::order::APPEARANCE;

use crate::cases::CASES;
use crate::picture::shaded;
use crate::steps::frame;

const LEAST: f64 = 4.5;
/// The lightest of the set, so the shade holds for any other put there.
const GALLERY: usize = 5;

fn light(pixel: u32) -> f64 {
    let linear = |shift: u32| {
        let v = f64::from(pixel >> shift & 0xFF) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
}

fn contrast(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn every_letter_stands_out_from_the_picture() {
    assert!(contrast(light(ON_BAR), light(BAR)) >= LEAST, "the text on the bar");
    let sizes = [(1280, 720), (1920, 1080), (3840, 2160)];
    let own = behind().expect("it is pinned");
    for ((w, h), of) in sizes.map(|s| (s, own)).into_iter().chain([((1920, 1080), GALLERY)]) {
        let art = shaded(of, w, h);
        let l = layout(w, h);
        for case in &CASES {
            let shot = frame(case.step, w, h, |ctx| {
                (case.set)(ctx);
                ctx.art = art.as_ptr() as u64;
            });
            let mut behind = vec![0; art.len()];
            ground(&mut behind, Some(&art), case.step == APPEARANCE);
            // The preview is a picture, not text; it stands in this box.
            let preview = |x: u32, y: u32| {
                case.step == APPEARANCE
                    && x >= l.col_x + l.px(524)
                    && (l.body_y..l.body_y + l.px(500)).contains(&y)
            };
            let (mut letters, mut worst) = (0usize, f64::MAX);
            for y in 2..h - 2 {
                for x in 2..w - 2 {
                    let at = (y * w + x) as usize;
                    let ink = shot.px[at];
                    let text = [FG, HINT, DIM, REFUSED, ACCENT].contains(&ink);
                    if !text || behind[at] == ink || preview(x, y) || in_bar(&shot.px, w, x, y) {
                        continue;
                    }
                    letters += 1;
                    // The lightest of the picture round the letter.
                    let near = (y - 2..=y + 2)
                        .flat_map(|y| (x - 2..=x + 2).map(move |x| (y * w + x) as usize))
                        .map(|i| light(behind[i]))
                        .fold(0.0, f64::max);
                    worst = worst.min(contrast(light(ink), near));
                }
            }
            assert!(letters > 1000, "{w}x{h}, {}: {letters} pixels of text", case.name);
            assert!(worst >= LEAST, "{w}x{h}, {} over {of}: {worst:.2}:1", case.name);
        }
    }
}

/// Whether (x, y) is on the solid bar, not a letter in its colour: a run of
/// it longer than any stroke.
fn in_bar(px: &[u32], w: u32, x: u32, y: u32) -> bool {
    let row = (y * w) as usize;
    let run = 40.min(w - x) as usize;
    px[row + x as usize] == BAR
        && (px[row + x as usize..row + x as usize + run].iter().all(|&p| p == BAR)
            || px[row + (x.max(40) - 40) as usize..=row + x as usize].iter().all(|&p| p == BAR))
}
