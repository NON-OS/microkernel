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

//! The approximations the scene runs on, against the standard library, and
//! the beats: the decode front only moves forward, a refusal is darker and
//! still, reduced motion is one frame however time passes, and a frame is
//! the same each time it is drawn.

use nonos_boot_scene::approx::{atan2, exp, sin, sqrt};
use nonos_boot_scene::beat::stage;
use nonos_boot_scene::{render, Beat, Moment};

#[test]
fn the_approximations_hold_to_the_standard_library() {
    for i in 0..2000 {
        let x = i as f32 * 0.01;
        assert!((sqrt(x) - x.sqrt()).abs() <= 1e-4 * (1.0 + x.sqrt()), "sqrt {x}");
        let a = (i as f32 - 1000.0) * 0.013;
        assert!((sin(a) - a.sin()).abs() < 2e-3, "sin {a}");
        let e = (i as f32 - 1500.0) * 0.006;
        assert!((exp(e) - e.exp()).abs() <= 2e-3 * e.exp(), "exp {e}");
        let (y, x2) = (sin(a), (a * 0.7).cos());
        assert!((atan2(y, x2) - y.atan2(x2)).abs() < 2e-3, "atan2 {y} {x2}");
    }
}

#[test]
fn every_hex_glyph_is_its_own() {
    use nonos_boot_scene::glyphs::distance;
    let ink = |n: u8| -> Vec<bool> {
        (0..12 * 8).map(|i| distance(n, (i % 8) as f32 + 0.5, (i / 8) as f32 + 0.5) < 0.6).collect()
    };
    let all: Vec<Vec<bool>> = (0..16).map(ink).collect();
    for a in 0..16 {
        for b in a + 1..16 {
            assert_ne!(all[a], all[b], "digits {a:x} and {b:x} draw the same");
        }
    }
}

fn at(beat: Beat, since_ms: u32) -> Moment<'static> {
    Moment { t_ms: 3000 + since_ms, beat, since_ms, reduced: false, data: &[0x5A; 32] }
}

#[test]
fn the_decode_front_only_moves_forward() {
    let order = [
        Beat::Firmware,
        Beat::Signature,
        Beat::Measure,
        Beat::Rollback,
        Beat::Handoff,
        Beat::Verified,
    ];
    let mut last = 0.0;
    for beat in order {
        for since in [0, 100, 300, 700, 2000] {
            let r = stage(&at(beat, since)).reveal;
            assert!(r >= last - 1e-6, "{beat:?} at {since} ms: {r} after {last}");
            last = r;
        }
    }
    assert!((last - 1.0).abs() < 1e-3, "verified has decoded everything");
}

fn mean(m: Moment) -> f64 {
    let (w, h) = (160, 90);
    let mut px = vec![0u32; w * h];
    render(&mut px, w, w as u32, h as u32, 1, &m);
    px.iter().map(|p| ((p >> 16) & 255) + ((p >> 8) & 255) + (p & 255)).sum::<u32>() as f64
        / px.len() as f64
}

#[test]
fn a_refusal_is_darker_than_a_boot_that_passes() {
    assert!(mean(at(Beat::Refused, 0)) < mean(at(Beat::Verified, 300)) * 0.8);
}

#[test]
fn reduced_motion_is_one_still_frame() {
    let still =
        |t_ms| Moment { t_ms, beat: Beat::Measure, since_ms: t_ms, reduced: true, data: &[1; 8] };
    let (w, h) = (160usize, 90usize);
    let (mut a, mut b) = (vec![0u32; w * h], vec![0u32; w * h]);
    render(&mut a, w, w as u32, h as u32, 1, &still(0));
    render(&mut b, w, w as u32, h as u32, 1, &still(0));
    assert_eq!(a, b, "the same frame twice");
    let moved = |t| stage(&still(t)).pose;
    assert_eq!(format!("{:?}", moved(0)), format!("{:?}", moved(9000)), "the mark does not move");
}
