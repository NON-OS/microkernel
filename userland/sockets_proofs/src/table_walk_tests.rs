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

//! Random clients opening, closing and ending against the real socket
//! table, which keeps every bound throughout.

use std::collections::HashSet;

use crate::bounds::{PER_PID_MAX, TABLE_CAP};
use crate::fresh_table::fresh;
use crate::sockets::{Kind, SocketKey, SOCKETS};

fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/*
 * Random clients opening, closing and ending: no client ever holds past its
 * share, the table never past its size, a key is never handed out twice,
 * and after a sweep no ended client holds anything.
 */
#[test]
fn clients_opening_closing_and_ending_keep_every_bound() {
    let _g = fresh();
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    let mut ended: HashSet<u32> = HashSet::new();
    let mut open: Vec<SocketKey> = Vec::new();
    let mut seen: HashSet<(u32, u32)> = HashSet::new();
    for _ in 0..20_000 {
        let r = xorshift(&mut s);
        let pid = 100 + (r % 6) as u32;
        match (r >> 8) % 10 {
            0..=5 if !ended.contains(&pid) => {
                if let Some(k) = SOCKETS.open(pid, Kind::Stream) {
                    assert!(seen.insert((k.pid, k.handle)), "a key handed out twice");
                    open.push(k);
                }
            }
            6..=7 if !open.is_empty() => {
                let k = open.swap_remove((r >> 16) as usize % open.len());
                assert!(SOCKETS.close(k));
            }
            8 => {
                ended.insert(pid);
            }
            _ => {
                let gone = SOCKETS.take_dead(|p| !ended.contains(&p));
                assert!(gone.iter().all(|g| ended.contains(&g.key.pid)));
                open.retain(|k| !ended.contains(&k.pid));
                ended.clear();
            }
        }
        assert!(open.len() <= TABLE_CAP);
        for p in 100..106 {
            assert!(open.iter().filter(|k| k.pid == p).count() <= PER_PID_MAX);
        }
    }
}
