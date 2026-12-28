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

//! Any run of writes to the serial console from any programs, at any times,
//! through the share of src/syscall/microkernel/serial_share/quota.rs as it
//! ships: no program echoes more than its share in a window, what is said
//! not echoed is never more than was held back, and a write is echoed whole
//! or not at all.

#![no_main]

use libfuzzer_sys::fuzz_target;
use std::collections::HashMap;

#[path = "../../../../src/syscall/microkernel/serial_share/quota.rs"]
mod quota;

use quota::{Echo, Quota, SHARE, WINDOW_MS};

fuzz_target!(|data: &[u8]| {
    let mut q = Quota::new();
    let mut now = 0u64;
    let mut echoed: HashMap<(u32, u64), usize> = HashMap::new();
    let (mut held, mut said) = (0u64, 0u64);
    for op in data.chunks_exact(4) {
        let group = u32::from(op[0] % 48);
        let len = usize::from(u16::from_le_bytes([op[1], op[2]]) % 300);
        now += u64::from(op[3]) * 40;
        if op[3] == 0xFF {
            said += q.ended(group).unwrap_or(0);
            assert!(said <= held, "said {said} of {held} held");
            continue;
        }
        match q.admit(group, len, now) {
            Echo::Write => *echoed.entry((group, now / WINDOW_MS)).or_default() += len,
            Echo::After(_, n) => {
                said += n;
                *echoed.entry((group, now / WINDOW_MS)).or_default() += len;
            }
            Echo::Not => held += len as u64,
        }
        said += q.orphaned().map_or(0, |(_, n)| n);
        assert!(said <= held, "said {said} of {held} held");
    }
    // Every program ended: each byte lost past a share was said, and once.
    for group in 0..48 {
        said += q.ended(group).unwrap_or(0);
    }
    assert_eq!(said, held, "said {said} of {held} held once every program ended");
    for ((group, window), bytes) in echoed {
        assert!(bytes <= SHARE, "program {group} echoed {bytes} in window {window}");
    }
});
