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

//! Any bytes as a monitor's EDID, through the mode the Intel driver lights
//! for a MODE_SET: its own `pick` and `matching` (display/timing_pick.rs)
//! over nonos_edid's timings, each made whole by nonos_modes' `resolve`.
//! The first byte seals the header and every block's checksum, so the
//! timings behind those gates are reached. Nothing panics. A timing `pick`
//! gives for a size is progressive and of exactly that size, so the plane
//! and the timing never disagree; it is the monitor's preferred timing of
//! that size where one resolves, else the one nearest 60 Hz; and
//! `matching` finds it again by its actives and totals, so a mode set can
//! always put it back. A timing made from a size alone keeps its sync
//! inside its blanking and has a clock.

#![no_main]

#[path = "../../../capsule_driver_intel_display/src/display/timing_pick.rs"]
mod timing_pick;

use libfuzzer_sys::fuzz_target;
use nonos_edid::{Detailed, Edid, Timing};
use nonos_modes::resolve;
use timing_pick::{matching, pick};

const BLOCK: usize = 128;
const HEADER: [u8; 8] = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];

fn shape(data: &[u8]) -> Vec<u8> {
    let Some((&mode, rest)) = data.split_first() else { return Vec::new() };
    let mut raw = rest.to_vec();
    if mode & 1 != 0 && raw.len() >= HEADER.len() {
        raw[..HEADER.len()].copy_from_slice(&HEADER);
    }
    if mode & 2 != 0 {
        for b in raw.chunks_exact_mut(BLOCK) {
            b[BLOCK - 1] = 0;
            let sum = b.iter().fold(0u8, |s, &v| s.wrapping_add(v));
            b[BLOCK - 1] = sum.wrapping_neg();
        }
    }
    raw
}

fn key(d: &Detailed) -> (u32, u32, u32, u32) {
    (d.h_active, d.v_active, d.h_total(), d.v_total())
}

/// A timing nonos_modes computed from a size and rate, not one the EDID
/// spelled out: its sync lies inside its blanking and it has a clock.
fn made_whole(t: &Timing, d: &Detailed) {
    assert!(d.pixel_khz > 0, "no clock for {}x{}", t.width, t.height);
    assert!(d.h_front + d.h_sync <= d.h_blank, "horizontal sync past the blanking");
    assert!(d.v_front + d.v_sync <= d.v_blank, "vertical sync past the blanking");
}

fuzz_target!(|data: &[u8]| {
    let raw = shape(data);
    let Ok(edid) = Edid::parse(&raw) else { return };
    let mut timings = Vec::new();
    edid.for_each_timing(&mut |t| {
        let d = resolve(&t);
        if let (None, Some(d)) = (t.detail, d) {
            made_whole(&t, &d);
        }
        timings.push((t, d));
    });
    let mut sizes: Vec<(u32, u32)> = timings.iter().map(|(t, _)| (t.width, t.height)).collect();
    sizes.sort_unstable();
    sizes.dedup();
    for &(w, h) in sizes.iter().take(16) {
        let want = timings
            .iter()
            .filter(|(t, _)| (t.width, t.height) == (w, h) && !t.interlaced)
            .filter_map(|(t, d)| Some((t.preferred, d.as_ref()?)));
        let preferred = want.clone().any(|(p, _)| p);
        let nearest = want
            .filter(|&(p, _)| p == preferred)
            .map(|(_, d)| d.refresh_mhz().abs_diff(60_000))
            .min();
        let got = pick(&raw, w, h);
        assert_eq!(got.is_some(), nearest.is_some(), "{w}x{h}: picked {got:?}");
        let Some(d) = got else { continue };
        assert!(!d.interlaced, "{w}x{h}: an interlaced timing picked");
        assert_eq!((d.width(), d.height()), (w, h), "the timing picked is another size");
        assert_eq!(Some(d.refresh_mhz().abs_diff(60_000)), nearest, "{w}x{h}: not the nearest");
        let again = matching(&raw, &d).expect("the timing picked is not found again");
        assert_eq!(key(&again), key(&d), "found again with other totals");
    }
});
