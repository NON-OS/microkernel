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

    /// The one capability the crypto calls ask for.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Capability {
        Crypto,
    }
}
pub mod check;
pub mod fs;
#[path = "hardware.rs"]
pub mod hardware;
pub mod heap;
pub mod log;
pub mod memory;
/// The calling process: a number a thread may set, 7 at first, and whether
/// it is still alive, as a test says.
pub mod process {
    use std::cell::Cell;

    thread_local! {
        static PID: Cell<u32> = const { Cell::new(7) };
        static ALIVE: Cell<bool> = const { Cell::new(true) };
    }

    pub use crate::argv_bound::ARGV_BYTES_MAX;

    pub fn current_pid() -> Option<u32> {
        Some(PID.with(Cell::get))
    }

    /// The process this thread calls as.
    pub fn be(pid: u32) {
        PID.with(|p| p.set(pid));
    }

    /// Let the process of this thread end, or live again.
    pub fn live(on: bool) {
        ALIVE.with(|a| a.set(on));
    }

    pub mod exit {
        pub fn alive(_pid: u32) -> bool {
            super::ALIVE.with(std::cell::Cell::get)
        }
    }
}

/// The bound of argv, as src/process ships it.
#[path = "../../../src/process/core/argv_bound.rs"]
pub mod argv_bound;
/// The heap's constants, as src/memory/heap ships them.
#[path = "../../../src/memory/heap/constants.rs"]
pub mod heap_constants;
/// The key and signature lengths the decoders accept.
#[path = "../../../src/crypto/asymmetric/alg_id"]
pub mod alg_id {
    pub mod lengths;
    pub mod types {
        pub enum AlgId {
            Ed25519,
            MlDsa44,
            MlDsa65,
            MlDsa87,
        }
    }
    pub use lengths::*;
}
#[path = "../../../src/security/nonos_id_cert/schema/constants.rs"]
pub mod cert_constants;
/// The bounds of a manifest and of a certificate, as they ship.
#[path = "../../../src/security/capsule_manifest/schema/constants.rs"]
pub mod manifest_constants;

pub mod crypto {
    pub mod asymmetric {
        pub use crate::alg_id;
    }

    std::thread_local! {
        /// Wipes made since last asked, the last one's length, and whether
        /// every one read zero after: held in cells, so a wipe asks the heap
        /// for nothing.
        static WIPES: std::cell::Cell<(usize, usize, bool)> = const { std::cell::Cell::new((0, 0, true)) };
    }

    /// Zero `buffer`, as the kernel's wipe does, and note its length and
    /// whether every byte of it then reads zero.
    pub fn secure_zero(buffer: &mut [u8]) {
        buffer.fill(0);
        let zero = buffer.iter().all(|&b| b == 0);
        WIPES.with(|w| {
            let (n, _, all) = w.get();
            w.set((n + 1, buffer.len(), all && zero));
        });
    }

    /// The wipes this thread made since it last asked: how many, the last
    /// one's length, and whether each read all zero after.
    pub fn take_wipes() -> (usize, usize, bool) {
        WIPES.with(|w| w.replace((0, 0, true)))
    }

    /// The seeded source the IPC key is drawn from: a draw fills its buffer
    /// with the byte this thread gives, or, given none, fills half of it
    /// and refuses.
    pub mod random_api {
        std::thread_local! {
            pub static GIVE: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
        }

        /// No seeded randomness.
        #[derive(Debug)]
        pub struct Unseeded;

        pub fn get_bytes_secure(buffer: &mut [u8]) -> Result<(), Unseeded> {
            match GIVE.get() {
                Some(byte) => {
                    buffer.fill(byte);
                    Ok(())
                }
                None => {
                    let half = buffer.len() / 2;
                    buffer[..half].fill(0xEE);
                    Err(Unseeded)
                }
            }
        }
    }
}

/// The kernel's client of the crypto capsule, over the lifecycle in
/// services: every caller holds CAP_CRYPTO, and the capsule is always up.
#[path = "../../../src/security/crypto_capsule"]
pub mod crypto_capsule {
    pub mod client;
    pub mod error;
    mod protocol;

    pub use error::CryptoCapsuleError;

    mod capability {
        pub fn gate_hash() -> Result<u32, super::error::CryptoCapsuleError> {
            Ok(7)
        }
    }

    /// The inbox the client's replies come to, which spawning names.
    pub fn reply_inbox() -> &'static str {
        client::REPLY_INBOX
    }

    mod state {
        use crate::services::lifecycle::CapsuleState;

        static STATE: CapsuleState = CapsuleState::new();

        pub fn shared_state() -> &'static CapsuleState {
            &STATE
        }
    }
}

pub mod security {
    pub use crate::crypto_capsule;
    pub mod capsule_manifest {
        pub use crate::manifest_constants::*;
    }
    pub mod nonos_id_cert {
        pub use crate::cert_constants::*;
    }
}

/// The caller's group: none here, so each process is its own.
pub mod services {
    pub mod lifecycle;

    pub mod registry {
        pub fn caller_group() -> Option<u32> {
            None
        }
    }
}

/// A yield between pieces of a copy, which serves as the real one may.
pub mod sched {
    pub fn yield_now() {
        crate::model::serve();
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
        pub mod hash;
        mod wipe;

        /// Whether `expected` is the checksum of a message, as a receiver
        /// checks it.
        pub fn verify(from: &str, to: &str, data: &[u8], ts_ms: u64, expected: u64) -> bool {
            hash::verify_checksum(from, to, data, ts_ms, expected)
        }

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
