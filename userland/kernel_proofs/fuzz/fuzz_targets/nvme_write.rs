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

//! Any LBA size, MDTS and run of bad replies from the NVMe driver capsule,
//! against the kernel's sector writes through
//! `src/hardware/nvme_capsule/client` as it ships, with only the transport,
//! the caller gate, the generation, the lock wait and the log stood in for:
//! a write through a namespace the client cannot address is refused; every
//! capsule command is of whole LBAs within MDTS and the buffer, and a write
//! carries exactly its LBAs' bytes; only the LBAs the sectors touch are
//! written, each once and in order; every byte of the drive is what it held
//! or, inside the sectors, the caller's byte, so a part of an LBA is patched
//! and never a byte beside it; a write taken leaves the caller's bytes on
//! the drive; and the first bad reply ends the write with its error.

#![no_main]

extern crate alloc;

use std::cell::{Cell, RefCell};

use libfuzzer_sys::fuzz_target;

thread_local! {
    static DRIVE: RefCell<drive::Drive> = RefCell::new(drive::Drive::default());
    static GENERATION: Cell<u64> = const { Cell::new(0) };
}

mod services {
    pub mod lifecycle {
        pub mod transport {
            use core::sync::atomic::{AtomicU32, Ordering};

            pub fn next_request_id(seq: &AtomicU32) -> u32 {
                seq.fetch_add(1, Ordering::Relaxed)
            }

            pub fn lock_yielding<T>(m: &spin::Mutex<T>) -> spin::MutexGuard<'_, T> {
                m.lock()
            }
        }
    }
}

mod log {
    macro_rules! quiet {
        ($($t:tt)*) => {{ let _ = format_args!($($t)*); }};
    }
    pub(crate) use quiet as warn;
}

#[path = "nvme_write_mount.rs"]
mod hardware;

#[path = "nvme_write_drive.rs"]
mod drive;

#[path = "nvme_write_check.rs"]
mod check;

fuzz_target!(|data: &[u8]| {
    let Some((&[ls, mdts, s0, s1, nsect, salt], bad)) = data.split_first_chunk::<6>() else {
        return;
    };
    // A new generation each run, so no layout is kept from the last drive.
    GENERATION.with(|g| g.set(g.get() + 1));
    let sector = u64::from(u16::from_le_bytes([s0, s1]));
    check::run(ls, mdts, sector, usize::from(nsect), salt, bad);
});
