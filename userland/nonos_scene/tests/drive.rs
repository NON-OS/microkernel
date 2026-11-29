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

//! The counter-to-scene mapping, on the host.

use nonos_scene::drive::{log2, Drive, Totals};
use nonos_scene::WINDOWS;

fn at(ms: u64, switches: u64, ipc: u64) -> Totals {
    Totals { switches, ipc, at_ms: ms, ..Default::default() }
}

#[test]
fn log2_is_close() {
    for &(x, want) in &[(2.0, 1.0), (1024.0, 10.0), (3.0, 1.584_962_501), (1.0e9, 29.897_352_853)] {
        assert!((log2(x) - want).abs() < 1.0e-6, "{x}: {}", log2(x));
    }
}

#[test]
fn first_sample_is_a_baseline() {
    let mut d = Drive::new();
    let i = d.sample(at(1000, 5_000_000, 10));
    assert_eq!(i.windows, [0.0; WINDOWS]);
    assert_eq!(i.release, 0);
}

#[test]
fn steady_rate_settles_and_holds() {
    let mut d = Drive::new();
    let mut s = 0;
    let mut last = 0;
    for k in 0..400u64 {
        s += 800 / 4; // 800 switches a second, sampled every 250 ms
        let i = d.sample(at(k * 250, s, k * 10));
        last = i.windows.iter().filter(|&&w| w > 0.0).count();
    }
    // log2(800 / 100) = 3: three windows, and no particles at a steady pace.
    assert_eq!(last, 3);
    let i = d.sample(at(400 * 250, s + 200, 4000));
    assert_eq!(i.release, 0);
}
