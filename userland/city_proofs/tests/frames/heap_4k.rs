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
//! The heap of the City at 4K: each look D steps to, drawn and graded at
//! 3840x2160 (the whole screen, the most a full screen window paints) with
//! its decoration moving and the trail on, peaks with the City other
//! blocks at three quarters of the 128 MiB heap at most, the quarter
//! budget.rs keeps back left free, and keeps the trail (a cell to each 2x2
//! block at 4K) under the neon looks. The frame itself is the window
//! surface, mapped, not the heap.

use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::counted::{blocks, from_now, live, peak, LARGE_BLOCK};
use super::neon::neon_city;
use crate::city::grade::cells;
use crate::city::looks::{Look, Looks};

const W: u32 = 3840;
const H: u32 = 2160;
const MIB: isize = 1 << 20;
/// Frames a look is drawn; CITY_4K_FRAMES=220 fills the kept towers.
const FRAMES: u64 = 6;

/// Draw `frames` frames of each look in turn, motion on, the heap room
/// for the caches and the trail given by `room` of what the looks hold:
/// the name of each look, the most it held, and what it held at its end, in MiB.
fn peaks(room: impl Fn(isize) -> Option<usize>, frames: u64) -> Vec<(&'static str, isize, isize)> {
    let city = neon_city();
    let mut px = vec![0u32; (W * H) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let (base, mut looks, mut out) = (live(), Looks::default(), Vec::new());
    let mut look = Look::Ascii;
    for n in 0..5u64 {
        from_now();
        for f in 0..frames {
            looks.before(theme, true, room(live() - base));
            let at = (city.t_ms, (n * frames + f) * 16);
            looks.draw(look, &city, at, (&mut px, W as usize), (W, H)).unwrap();
            looks.grade.apply(&CITY_THEMES[theme], (&mut px, W as usize), (W, H), true);
        }
        out.push((look.name(), (peak() - base) / MIB, (live() - base) / MIB));
        look = look.next();
    }
    out
}

/// The heap of the City, as main.rs asks for it.
const CAP: isize = 128 * MIB;
/// What budget.rs keeps back, and what the City holds besides the looks
/// (its city, recordings, timeline and HUD), taken generously.
const RESERVE: isize = CAP / 4;
const OTHER: isize = 24 * MIB;
/// The least the heap keeps free at the peak of any look, the City other
/// blocks counted: a quarter, the share budget.rs keeps back, so a peak
/// never reaches into the blocks a fragmented heap may not have.
const HEADROOM: isize = CAP / 4;

#[test]
fn every_look_at_4k_holds_within_the_heap() {
    let room = |used: isize| Some((CAP - OTHER - used - RESERVE).max(0) as usize);
    let frames =
        std::env::var("CITY_4K_FRAMES").ok().and_then(|f| f.parse().ok()).unwrap_or(FRAMES);
    let got = peaks(room, frames);
    eprintln!("4K, motion on, {frames} frames a look: (look, peak, held) MiB {got:?}");
    let trail = (cells(W as usize, H as usize, true) * 4) as isize / MIB;
    for (look, peak, held) in got {
        assert!(OTHER + peak * MIB <= CAP - HEADROOM, "{look} at 4K peaked at {peak} MiB");
        if look != "Blueprint" && look != "Model city" {
            assert!(held >= trail, "{look} at 4K let the {trail} MiB trail go: held {held} MiB");
        }
    }
}

/// Once each look has drawn, D round the looks again asks for no block of
/// a MiB or more: every buffer the size of a picture is kept from the first
/// round, so a heap that has since held other blocks is never asked for a
/// run that large again. The largest block any look asks for is the trail.
#[test]
fn a_second_round_of_the_looks_asks_for_no_large_block() {
    let room = |used: isize| Some((CAP - OTHER - used - RESERVE).max(0) as usize);
    let (city, mut looks) = (neon_city(), Looks::default());
    let mut px = vec![0u32; (W * H) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let base = live();
    let mut round = |deco: u64, looks: &mut Looks| {
        from_now();
        let mut look = Look::Ascii;
        for n in 0..4u64 {
            for f in 0..3 {
                looks.before(theme, true, room(live() - base));
                let at = (city.t_ms, deco + (n * 3 + f) * 16);
                looks.draw(look, &city, at, (&mut px, W as usize), (W, H)).unwrap();
                looks.grade.apply(&CITY_THEMES[theme], (&mut px, W as usize), (W, H), true);
            }
            look = look.next();
        }
        blocks()
    };
    let (largest, _) = round(0, &mut looks);
    let trail = cells(W as usize, H as usize, true) * 4;
    assert_eq!(largest, trail, "the trail, a cell to each 2x2 block, is the largest block");
    let (largest, large) = round(1 << 20, &mut looks);
    assert_eq!(large, 0, "the second round asked for {large} blocks of {LARGE_BLOCK} B or more, the largest {largest}");
}
