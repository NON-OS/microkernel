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

use nonos_scene::drive::{Drive, Totals};

fn at(ms: u64, switches: u64, ipc: u64) -> Totals {
    Totals { switches, ipc, at_ms: ms, ..Default::default() }
}

#[test]
fn jitter_inside_the_deadband_does_not_flicker() {
    let mut d = Drive::new();
    let mut s = 0u64;
    let mut seen = Vec::new();
    for k in 0..800u64 {
        // Between 560 and 1040 a second: log2 between 2.5 and 3.4, all
        // inside the deadband around three windows.
        let rate = if k % 2 == 0 { 560 } else { 1040 };
        s += rate / 4;
        let i = d.sample(at(k * 250, s, 0));
        if k > 200 {
            seen.push(i.windows.iter().filter(|&&w| w > 0.0).count());
        }
    }
    assert!(seen.windows(2).all(|w| w[0] == w[1]), "flickered: {seen:?}");
}

#[test]
fn a_counter_reset_is_a_new_baseline() {
    let mut d = Drive::new();
    d.sample(at(1000, 1_000_000, 0));
    let i = d.sample(at(1250, 10, 0));
    assert_eq!(i.release, 0);
    let i = d.sample(at(1000, 20, 0));
    assert_eq!(i.release, 0);
}

#[test]
fn an_ipc_surge_releases_particles() {
    let mut d = Drive::new();
    let mut ipc = 0;
    for k in 0..80u64 {
        ipc += 100;
        d.sample(at(k * 250, k * 100, ipc));
    }
    let mut n = 0;
    for k in 80..88u64 {
        ipc += 100_000;
        n += d.sample(at(k * 250, k * 100, ipc)).release;
    }
    assert!(n > 0);
}
