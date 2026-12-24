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

//! When the poll loop looks at the ports: every 64 ms while no report comes
//! in, first 64 ms after the last one; every 100 ms while reports keep
//! coming; and 8 ms after the last look once a read failed.

use super::rescan::{Rescan, BUSY_RESCAN_MS, FAILED_RESCAN_MS, RESCAN_MS};

#[test]
fn the_ports_are_looked_at_every_64_ms_while_quiet() {
    let mut r = Rescan::new(0);
    let quiet: Vec<u64> = (0..300).filter(|&t| r.rescan(t)).collect();
    assert_eq!(quiet, [64, 128, 192, 256]);
}

#[test]
fn reports_coming_put_the_ports_off_no_longer_than_100_ms() {
    let mut r = Rescan::new(0);
    let mut seen = Vec::new();
    for t in 0..1_000 {
        if t < 500 {
            r.heard(t);
        }
        if r.rescan(t) {
            seen.push(t);
        }
    }
    let (busy, quiet): (Vec<u64>, Vec<u64>) = seen.iter().partition(|&&t| t <= 500);
    assert_eq!(busy, [100, 200, 300, 400, 500], "{seen:?}");
    assert_eq!(quiet[0], 500 + RESCAN_MS, "{seen:?}");
    assert!(quiet.windows(2).all(|w| w[1] - w[0] == RESCAN_MS), "{seen:?}");
    assert!(seen.windows(2).all(|w| w[1] - w[0] <= BUSY_RESCAN_MS), "{seen:?}");
}

#[test]
fn a_failed_read_has_the_ports_looked_at_soon() {
    let mut r = Rescan::new(0);
    assert!(r.rescan(64));
    r.heard(65);
    r.failed();
    assert!(!r.rescan(64 + FAILED_RESCAN_MS - 1));
    assert!(r.rescan(64 + FAILED_RESCAN_MS));
    // Long past the last look, a failure has the ports looked at at once.
    let mut r = Rescan::new(0);
    r.failed();
    assert!(r.rescan(FAILED_RESCAN_MS));
    r.failed();
    assert!(!r.rescan(FAILED_RESCAN_MS + 1));
    assert!(r.rescan(2 * FAILED_RESCAN_MS));
}
