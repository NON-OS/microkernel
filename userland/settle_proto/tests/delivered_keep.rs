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

//! The DELIVERED scan: a node flooding Delivered logs cannot grow the answer
//! past MAX_KEYS + 2, and the asked order is still found past the flood.

use nonos_settle_proto::*;

fn pair(n: usize) -> ([u8; 32], [u8; 32]) {
    let mut o = [0; 32];
    o[..8].copy_from_slice(&(n as u64).to_le_bytes());
    (o, [9; 32])
}

#[test]
fn a_flood_stops_at_max_keys_and_the_ask_still_lands() {
    let ask = pair(100_000).0;
    let mut out = Vec::new();
    for n in 0..4 * MAX_KEYS {
        keep(&mut out, pair(n), &ask);
    }
    assert_eq!(out.len(), MAX_KEYS + 1);
    keep(&mut out, (ask, [1; 32]), &ask);
    keep(&mut out, (ask, [2; 32]), &ask);
    assert_eq!(out.len(), MAX_KEYS + 2, "only the first naming the ask");
    assert_eq!(out.iter().find(|p| p.0 == ask), Some(&(ask, [1; 32])));
}

#[test]
fn under_the_limit_every_pair_is_kept() {
    let ask = pair(1).0;
    let mut out = Vec::new();
    for n in 0..=MAX_KEYS {
        keep(&mut out, pair(n), &ask);
    }
    assert_eq!(out.len(), MAX_KEYS + 1);
    assert_eq!(out.iter().filter(|p| p.0 == ask).count(), 1);
}
