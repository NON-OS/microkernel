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

//! Two stores reconciled as two machines would: summaries compared from the
//! root, a differing bucket split again until both sides hold at most LEAF
//! pairs in it, then the records each lacks sent across and applied.

#![allow(dead_code)]

use world_record::recon::{differing, needs, DEPTH, LEAF};
use world_record::store::Store;

pub const NOW: u64 = 1_800_000_000_000;
pub const DAY: u64 = 24 * 3_600_000;

/// Rounds of summaries exchanged, and records sent.
pub fn reconcile(a: &mut Store, b: &mut Store) -> (usize, usize) {
    let (mut rounds, mut sent) = (0, 0);
    let mut queue = vec![Vec::new()];
    while let Some(p) = queue.pop() {
        rounds += 1;
        let (sa, sb) = (a.summary(&p).unwrap(), b.summary(&p).unwrap());
        for c in differing(&sa, &sb) {
            let mut child = p.clone();
            child.push(c);
            let (ea, eb) = (a.entries(&child).unwrap(), b.entries(&child).unwrap());
            if (ea.len() > LEAF || eb.len() > LEAF) && child.len() < DEPTH {
                queue.push(child);
                continue;
            }
            let (send, want) = needs(&ea, &eb);
            for id in send {
                b.apply(a.get(&id).unwrap().bytes.clone(), NOW).unwrap();
                sent += 1;
            }
            for id in want {
                a.apply(b.get(&id).unwrap().bytes.clone(), NOW).unwrap();
                sent += 1;
            }
        }
    }
    (rounds, sent)
}
