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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! Decoration on a clock of its own: with the decorative clock held, the
//! records' clock moving on changes no pixel of a settled city; moving only
//! the decorative clock moves the decoration; and with motion off the
//! decorative clock does not move at all. Both the model view and the neon
//! and ASCII looks.

#[path = "../../../capsule_city/src/city/deco.rs"]
mod deco;

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use nonos_city::{render, render_with, City, Frame};
use nonos_eventlog::{ComputeLoad, Event};

const HOUR: u64 = 3_600_000;

fn shot(city: &City, now: u64, deco: u64) -> Vec<u32> {
    let mut px = vec![0u32; 960 * 540];
    render_with(city, now, deco, &mut Frame::new(&mut px, 960, 960, 540).unwrap());
    px
}

/// The recorded city with its plant under load, so steam rises over it as
/// well as figures climbing scaffolds.
fn city() -> City {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    let load = ComputeLoad { busy_permille: 900, processes: 12, mem_kb: 1 << 20 };
    city.apply_event(city.t_ms, &Event::ComputeLoad(load));
    city
}

#[test]
fn the_records_clock_moves_no_decoration() {
    let city = city();
    let settled = city.t_ms + HOUR;
    for deco in [0, 450, 1_234, 99_999] {
        let a = shot(&city, settled, deco);
        assert!(a == shot(&city, settled + 7_919, deco), "deco {deco}: a record tick moved it");
        assert!(a == shot(&city, settled + HOUR, deco), "deco {deco}: an hour moved it");
    }
}

#[test]
fn the_decorative_clock_moves_the_decoration() {
    let city = city();
    let settled = city.t_ms + HOUR;
    assert!(shot(&city, settled, 0) != shot(&city, settled, 700), "nothing decorative moved");
}

#[test]
fn a_replay_draws_its_decoration_on_the_records_clock() {
    let city = city();
    let mut px = vec![0u32; 960 * 540];
    render(&city, city.t_ms, &mut Frame::new(&mut px, 960, 960, 540).unwrap());
    assert!(px == shot(&city, city.t_ms, city.t_ms));
}

#[test]
fn with_motion_off_the_decorative_clock_stands_still() {
    let mut on = 0;
    let mut off = 640;
    for _ in 0..100 {
        on = deco::advance(on, true);
        off = deco::advance(off, false);
    }
    assert_eq!((on, off), (100 * deco::STEP_MS, 640));
}

/// The neon look of `city`, drawn by `neon` at the two clocks.
fn neon_shot(neon: &mut Neon, city: &City, now: u64, deco: u64) -> Vec<u32> {
    neon.render_with(city, (now, deco), (TILE * 4, TILE * 4), 2, 240, 135);
    neon.out.clone()
}

#[test]
fn the_records_clock_moves_no_neon_decoration() {
    let city = city();
    let settled = city.t_ms + HOUR;
    for deco in [0, 450, 1_234, 99_999] {
        let a = neon_shot(&mut Neon::new(), &city, settled, deco);
        let tick = neon_shot(&mut Neon::new(), &city, settled + 7_919, deco);
        assert!(a == tick, "deco {deco}: a record tick moved the neon city");
        let hour = neon_shot(&mut Neon::new(), &city, settled + HOUR, deco);
        assert!(a == hour, "deco {deco}: an hour moved the neon city");
    }
}

#[test]
fn the_decorative_clock_moves_the_neon_decoration() {
    let city = city();
    let settled = city.t_ms + HOUR;
    let a = neon_shot(&mut Neon::new(), &city, settled, 0);
    assert!(a != neon_shot(&mut Neon::new(), &city, settled, 1_000), "nothing moved");
}

/// Frame after frame from one renderer, as the City paints with motion off:
/// the records' clock runs at 60 Hz and the picture does not change.
#[test]
fn with_motion_off_a_running_neon_city_stands_still() {
    let city = city();
    let mut neon = Neon::new();
    let mut now = city.t_ms + HOUR;
    let first = neon_shot(&mut neon, &city, now, 640);
    for _ in 0..120 {
        now += 16;
        assert!(neon_shot(&mut neon, &city, now, 640) == first, "moved at {now}");
    }
}
