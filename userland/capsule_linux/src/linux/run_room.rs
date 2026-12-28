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

//! Why a run whose program did not read was short of memory, in words the
//! person sees. A machine with less than 2 GiB free gives a run the 64 MiB
//! heap (heap.rs), and a program larger than that heap holds failed with a
//! reason only the serial log carried: Telegram's 102 MB program, opened
//! from the store on a 4 GiB machine, showed nothing at all. Pure, so the
//! host proofs hold the rule and the words.

use alloc::string::String;

/// What a heap holds beside the program it read (heap.rs).
pub const BESIDE: u64 = 16 << 20;
/// Free memory a run needs for the heap that holds a large program.
pub const SPARE_MIB: u64 = 2048;
/// The longest notice the desktop shell shows (its NOTIFY_BODY_MAX).
pub const NOTICE_MAX: usize = 128;

/// The memory a run needed and what was free, both in MiB; free is None
/// when the machine did not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Short {
    pub need_mib: u64,
    pub free_mib: Option<u64>,
}

/// Short when a program of `program` bytes did not read in a heap of
/// `heap` bytes that is not the large one, and is more than that heap
/// holds beside its own state; None when the heap was large or the program
/// fitted, so the reason lies elsewhere.
pub fn short(program: u64, heap: u64, large: bool, free_kb: Option<u64>) -> Option<Short> {
    if large || program.saturating_add(BESIDE) <= heap {
        return None;
    }
    Some(Short { need_mib: SPARE_MIB, free_mib: free_kb.map(|kb| kb >> 10) })
}

/// The notice for `name`: what it needs, what is free and what to do, at
/// most NOTICE_MAX bytes with the name cut to fit, never the words.
pub fn words(name: &str, s: Short) -> String {
    let free = match s.free_mib {
        Some(mib) => alloc::format!("{mib} MiB is free"),
        None => String::from("free memory is not known"),
    };
    let tail = alloc::format!(
        " needs {} MiB of free memory to start; {free}. Close other apps and open it again",
        s.need_mib
    );
    let room = NOTICE_MAX.saturating_sub(tail.len());
    let mut cut = name.len().min(room);
    while !name.is_char_boundary(cut) {
        cut -= 1;
    }
    let mut out = String::from(&name[..cut]);
    out.push_str(&tail);
    out
}
