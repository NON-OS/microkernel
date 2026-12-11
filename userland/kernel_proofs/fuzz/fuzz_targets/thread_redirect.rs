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

//! The decision of MkThreadRedirect (src/process/redirect/decide.rs, mounted
//! unchanged) on any op word, address, thread id and target the input
//! names: it never panics, takes only ops 0, 1 and 2, only a user-half
//! handler, and marks a thread only when an independent reading of
//! the table of adr/0002-thread-redirect.md says it may.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/process/redirect/decide.rs"]
mod decide;
use decide::{handler, op, redirect, Refusal, Target};

const MAX: u64 = 0x0000_7FFF_FFFF_FFFF;

fn word(b: &[u8], at: usize) -> u64 {
    let mut w = [0u8; 8];
    for (i, x) in w.iter_mut().enumerate() {
        *x = b.get(at + i).copied().unwrap_or(0);
    }
    u64::from_le_bytes(w)
}

fuzz_target!(|b: &[u8]| {
    let (w0, w1, w2) = (word(b, 0), word(b, 8), word(b, 16));
    let flags = b.get(24).copied().unwrap_or(0);
    assert_eq!(op(w0).is_some(), w0 <= 2);
    assert_eq!(handler(w1, MAX).is_ok(), w1 <= MAX);
    let (caller, group) = (w2 as u32, (w2 >> 32) as u32);
    let target = Target {
        group: (flags & 1 != 0).then_some(if flags & 2 != 0 { group } else { group ^ 1 }),
        is_guest: flags & 4 != 0,
        pending: flags & 8 != 0,
    };
    let h = if flags & 16 != 0 { 0 } else { w0 | 1 };
    let got = redirect(w1, caller, group, h, target);
    let want = if w1 > u64::from(u32::MAX) {
        Err(Refusal::Invalid)
    } else if target.group != Some(group) {
        Err(Refusal::NoThread)
    } else if w1 as u32 == caller {
        Err(Refusal::Invalid)
    } else if target.is_guest {
        Err(Refusal::Guest)
    } else if h == 0 {
        Err(Refusal::Invalid)
    } else if target.pending {
        Err(Refusal::Busy)
    } else {
        Ok(w1 as u32)
    };
    assert_eq!(got, want);
});
