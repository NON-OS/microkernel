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

//! The kernel's `src/usercopy` as it ships, over `model`: page tables and
//! frames that are host pages, the x86_64 descriptor of the kernel tree, and
//! a shootdown serve point a test can turn into another CPU's unmap.

extern crate alloc;

pub mod arch;
/// The capabilities of a caller as bits: here they are held as bits already.
pub mod capabilities {
    pub fn caps_to_bits(held: &u64) -> u64 {
        *held
    }
}
pub mod check;
pub mod fs;
#[path = "hardware.rs"]
pub mod hardware;
pub mod heap;
pub mod log;
pub mod memory;
/// The calling process: always one, with a number of its own.
pub mod process {
    pub fn current_pid() -> Option<u32> {
        Some(7)
    }
}
pub mod model;
pub mod smp;
pub mod syscall;

/// The payload of a message as src/ipc/nonos_channel ships it, beside a
/// message that holds only its bytes.
#[path = "../../../src/ipc"]
pub mod ipc {
    pub mod nonos_channel {
        mod wipe;

        pub use wipe::Payload;

        /// A copy of `data` the heap may refuse.
        pub fn copy(data: &[u8]) -> Result<alloc::vec::Vec<u8>, &'static str> {
            wipe::try_copy(data)
        }

        pub mod message {
            pub struct IpcMessage {
                pub data: alloc::vec::Vec<u8>,
            }
        }
    }
}

#[path = "../../../src/usercopy/mod.rs"]
pub mod usercopy;

#[cfg(test)]
mod tests;
