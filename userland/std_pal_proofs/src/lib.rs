// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the thread registers of the std layer and of libc.
//! `thread_regs` and `libc_entry` are their own files; `enter` and `leave`
//! stand in for the side of the kernel, and `unistd` for the exit of libc. The net
//! layer table of names off Direct is mounted as it is; it names std
//! collections through the crate root, which re-exports them here.

#![cfg_attr(test, feature(io_error_more, io_error_inprogress, io_error_uncategorized))]

pub(crate) use std::{collections, string, vec};

#[path = "../../../toolchain/nonos-std/sys/net/connection/nonos/name_map.rs"]
pub mod name_map;

#[path = "../../../toolchain/nonos-std/sys/pal/nonos/thread_regs.rs"]
pub mod thread_regs;

#[cfg(test)]
use sys::process::{refusal, search};
#[cfg(test)]
mod refusal_arms_tests;

// The start of a program by std: its files read, the form MkProcSpawn is
// asked in and the one request, mounted at the paths std names them and run
// on the kernel of fake_kernel.rs.
#[cfg(test)]
pub(crate) use std::{ffi, fs, io, path, sync};
#[cfg(test)]
mod fake_kernel;
#[cfg(test)]
mod form_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod sys;

// The store wait of spawn_proof, the capsule that starts the std suite.
#[cfg(test)]
#[path = "../../capsule_spawn_proof/src/parent/store.rs"]
mod launcher_store;
#[cfg(test)]
mod launcher_store_tests;

// The verdicts of spawn_proof checks, pure beside the checks.
#[cfg(test)]
#[path = "../../capsule_spawn_proof/src/copy_verdict.rs"]
mod copy_verdict;
#[cfg(test)]
mod copy_verdict_tests;
#[cfg(test)]
#[path = "../../capsule_spawn_proof/src/datagram_refusal.rs"]
mod datagram_refusal;
#[cfg(test)]
mod datagram_refusal_tests;
#[cfg(test)]
#[path = "../../capsule_spawn_proof/src/overflow_verdict.rs"]
mod overflow_verdict;
#[cfg(test)]
mod overflow_verdict_tests;

#[cfg(test)]
mod enter;
#[cfg(test)]
#[path = "../../libc/src/thread/entry.rs"]
mod libc_entry;
#[cfg(test)]
mod libc_entry_tests;
#[cfg(test)]
#[path = "../../vendor/mio/src/sys/nonos/refusal.rs"]
mod mio_refusal;
#[cfg(test)]
mod mio_refusal_tests;
#[cfg(test)]
mod name_map_tests;
#[cfg(test)]
mod net_bind_fake;
#[cfg(test)]
mod net_bind_tests;
#[cfg(test)]
mod net_consts_tests;
#[cfg(test)]
mod net_status;
#[cfg(test)]
mod net_status_tests;
#[cfg(test)]
mod os_error_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod socket2_answer_tests;
#[cfg(test)]
mod socket2_bind_tests;
#[cfg(test)]
#[path = "../../vendor/socket2-shim/src/socket/ephemeral.rs"]
mod socket2_ephemeral;
#[cfg(test)]
#[path = "../../vendor/socket2-shim/src/status.rs"]
mod socket2_status;
#[cfg(test)]
mod socket2_status_tests;
#[cfg(test)]
mod unistd {
    /// the thread exit of libc, here the bare Linux one.
    pub fn mk_exit(_status: i32) -> ! {
        crate::enter::leave()
    }
}
#[cfg(test)]
mod tls_tests;
#[cfg(test)]
mod trampoline_tests;

// The directory a process starts in: cwd=, else the root of a rooted process.
#[cfg(test)]
#[path = "../../../toolchain/nonos-std/sys/pal/nonos/start_dir.rs"]
mod start_dir;
#[cfg(test)]
mod start_dir_tests;

// How long a sleep and a timed futex wait of std last.
#[cfg(test)]
#[path = "../../../toolchain/nonos-std/sys/pal/nonos/waits.rs"]
mod waits;
#[cfg(test)]
mod waits_tests;
