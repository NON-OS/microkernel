// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The ledger type: Geist pairs that kern are set closer than their glyphs
//! side by side, every role has a face cut at each optical step, and an
//! edge blended in linear light is brighter than the same edge mixed in
//! sRGB codes.

use boot_screen_proofs::display::ink::{role_metrics, set, set_width, Role};
use boot_screen_proofs::screen::shoot;

/// What `f` returns on a `w` by `h` screen.
fn on<T: Default>(w: u32, h: u32, f: impl Fn() -> T) -> T {
    let mut out = T::default();
    shoot(w, h, 0, || out = f());
    out
}

#[test]
fn geist_pairs_kern_and_mono_does_not() {
    let (pair, apart) = on(1920, 1080, || {
        let one = |s: &[u8]| set_width(s, Role::Label, 0);
        (one(b"AV"), one(b"A") + one(b"V"))
    });
    assert!(pair < apart, "AV {pair} against {apart}");
    let (pair, apart) = on(1920, 1080, || {
        let one = |s: &[u8]| set_width(s, Role::Value, 0);
        (one(b"AV"), one(b"A") + one(b"V"))
    });
    assert_eq!(pair, apart, "mono keeps its pitch");
}

#[test]
fn every_role_has_a_face_sized_for_the_screen() {
    for (h, label) in [(768u32, 11u32), (1080, 15), (2160, 30)] {
        let px = on(h * 16 / 9, h, || role_metrics(Role::Label).px);
        assert_eq!(px, label, "label at {h} lines");
        for r in [Role::Value, Role::Telemetry, Role::Verified, Role::Time] {
            assert!(on(h * 16 / 9, h, || role_metrics(r).px) > 0, "a face at {h} lines");
        }
    }
}

#[test]
fn edges_blend_in_linear_light() {
    /* A white I over black: the partly covered edge pixels sit above the
    halfway code a sRGB mix gives half coverage. */
    let shot = shoot(1920, 1080, 0, || {
        set(100, 100, b"I", Role::Verified, 0xFFFF_FFFF, 0);
    });
    let grey: Vec<u32> = shot.px.iter().map(|p| p & 0xFF).filter(|&v| v > 0 && v < 255).collect();
    assert!(!grey.is_empty(), "the edge is anti-aliased");
    let mean = grey.iter().sum::<u32>() / grey.len() as u32;
    assert!(mean > 140, "edge mean {mean}");
}
