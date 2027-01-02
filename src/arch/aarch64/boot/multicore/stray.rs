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

//! The word a CPU leaves when it runs and the roster does not hold it: the
//! affinity it read, with STRAY set. The CPU may have its MMU off
//! (asm/spin_table_start.S) or no console, so the boot CPU says it. One word
//! for all of them: the last one stays.

use core::sync::atomic::{AtomicU64, Ordering};

use crate::arch::cache_flush::flush_and_fence;
use crate::sys::serial::Line;

/// Aff3 ends at bit 39, so no affinity reaches it.
const STRAY: u64 = 1 << 63;

/// Alone in its line, as the records are (start_record.rs).
#[repr(C, align(128))]
struct Word(AtomicU64);

#[no_mangle]
static AARCH64_START_STRAY: Word = Word(AtomicU64::new(0));

fn flush() {
    flush_and_fence(&raw const AARCH64_START_STRAY as u64, size_of::<Word>() as u64);
}

pub(super) fn leave(affinity: u64) {
    AARCH64_START_STRAY.0.store(affinity | STRAY, Ordering::Release);
    flush();
}

/// On the boot CPU, once the wait for the others is over.
pub(super) fn say() {
    flush();
    let word = AARCH64_START_STRAY.0.load(Ordering::Acquire);
    if word & STRAY != 0 {
        let mut line = Line::new();
        line.str(b"[SMP] a CPU read affinity ").hex(word & !STRAY);
        line.str(b", which no CPU of the roster has").end();
    }
}
