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

//! The JPEG cover plan (NKA-2026-094), fed the frame costs of the toolkit:
//! no plan holds more coefficients than MAX_COEF or more pixels than
//! MAX_PIXELS, for any declared size; the audit 65535 by 65535 cover has
//! none; and the player allocates its pixels fallibly, after the plan.

use nonos_toolkit::image::jpeg::coef::cost;

use crate::library::cover_plan::{plan, Plan, MAX_COEF, MAX_PIXELS, TARGET};

const COVER_ART: &str = include_str!("../../capsule_audio_player/src/library/cover_art.rs");

/// A JPEG that is a start marker and a baseline frame of `n` components.
fn header(w: u16, h: u16, n: u8) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xC0];
    b.extend_from_slice(&(8 + 3 * u16::from(n)).to_be_bytes());
    b.push(8);
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&w.to_be_bytes());
    b.push(n);
    for id in 1..=n {
        b.extend_from_slice(&[id, 0x11, 0]);
    }
    b
}

fn plan_of(w: u16, h: u16, n: u8) -> Option<Plan> {
    let c = cost(&header(w, h, n)).expect("a frame the toolkit reads");
    let p = plan(c.w, c.h, &c.coef)?;
    assert!(c.coef[p.shift as usize] <= MAX_COEF, "{w}x{h}x{n}");
    assert!(p.w * p.h <= MAX_PIXELS, "{w}x{h}x{n}");
    Some(p)
}

#[test]
fn no_plan_is_over_either_cap_for_any_declared_size() {
    let sides =
        (1..=65_535u32).step_by(257).chain([1, 319, 320, 640, 2048, 16_384, 16_385, 65_535]);
    let sides: Vec<u16> = sides.map(|s| s as u16).collect();
    for &w in &sides {
        for &h in &sides {
            for n in [1, 3] {
                plan_of(w, h, n);
            }
        }
    }
}

#[test]
fn the_audit_cover_of_65535_square_has_no_plan() {
    assert_eq!(plan_of(65_535, 65_535, 1), None);
    assert_eq!(plan_of(65_535, 65_535, 3), None);
}

#[test]
fn an_ordinary_cover_is_still_decoded_at_about_the_target() {
    let p = plan_of(1_000, 1_000, 3).expect("a 1000 square cover");
    assert!(p.w as u32 >= TARGET && p.h as u32 >= TARGET);
    assert_eq!(plan_of(300, 300, 3), Some(Plan { shift: 0, w: 300, h: 300 }));
}

#[test]
fn the_player_plans_before_it_allocates_and_allocates_fallibly() {
    let at = |s: &str| COVER_ART.find(s).unwrap_or_else(|| panic!("{s}"));
    assert!(at("let p = plan(c.w, c.h, &c.coef)?;") < at("px.try_reserve_exact(w * h).ok()?;"));
    assert!(!COVER_ART.contains("vec![0u32; w.checked_mul(h)?]"));
}

#[path = "audio_peaks_edge_tests.rs"]
mod peaks_edges;

#[path = "audio_cover_plan_tests.rs"]
mod cover_plan_edges;
