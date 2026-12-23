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

//! Any run of reserves, drops and thread teardowns on the ledger of bytes
//! MkCapsuleLoad calls hold, mounted by path as the kernel builds it: the
//! ledger's sum is always the bytes of the holds still live, a reserve is
//! refused for a gone caller, past the bound, past its process's share or
//! with every slot taken, and a hold a teardown took back gives nothing
//! back twice.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spin::Mutex;

#[path = "../../../../src/syscall/microkernel/capsule_load/held_bytes.rs"]
mod held_bytes;

use held_bytes::{reserve, Ledger, CALLS};

const BOUND: usize = 1 << 20;
/// One process's share: half the bound.
const OWN: usize = BOUND / 2;

fuzz_target!(|data: &[u8]| {
    let ledger = Mutex::new(Ledger::new());
    let mut live: Vec<(u32, usize, bool, held_bytes::Held<'_>)> = Vec::new();
    // Threads 0 to 7 are of three processes.
    let group_of = |t: u32| t % 3;
    for op in data.chunks_exact(3).take(600) {
        let thread = u32::from(op[0] & 7);
        let sum: usize = live.iter().filter(|h| h.2).map(|h| h.1).sum();
        match op[0] >> 6 {
            0 | 1 => {
                let bytes = usize::from(u16::from_le_bytes([op[1], op[2]])) * 16;
                let alive = op[0] & 8 != 0;
                let kept = live.iter().filter(|h| h.2 && h.1 > 0).count();
                let group = group_of(thread);
                let own: usize =
                    live.iter().filter(|h| h.2 && group_of(h.0) == group).map(|h| h.1).sum();
                let admitted = |s: usize, o: usize| s + bytes <= BOUND && o + bytes <= OWN;
                let got = reserve(&ledger, thread, group, || alive, bytes, admitted);
                let room = bytes == 0 || kept < CALLS;
                assert_eq!(
                    got.is_some(),
                    alive && sum + bytes <= BOUND && own + bytes <= OWN && room
                );
                if let Some(h) = got {
                    live.push((thread, bytes, true, h));
                }
            }
            2 if !live.is_empty() => {
                let (_, bytes, counted, h) = live.remove(usize::from(op[1]) % live.len());
                drop(h);
                let after = ledger.lock().sum();
                assert_eq!(after, sum - if counted { bytes } else { 0 });
            }
            _ => {
                ledger.lock().forget(thread);
                for h in live.iter_mut().filter(|h| h.0 == thread) {
                    h.2 = false;
                }
            }
        }
        let want: usize = live.iter().filter(|h| h.2).map(|h| h.1).sum();
        assert_eq!(ledger.lock().sum(), want, "the sum is the bytes of the live holds");
        for g in 0..3 {
            let mine: usize = live.iter().filter(|h| h.2 && group_of(h.0) == g).map(|h| h.1).sum();
            assert_eq!(ledger.lock().held_by_group(g), mine, "process {g}");
            assert!(mine <= OWN, "process {g} holds {mine}, past its share");
        }
    }
});
