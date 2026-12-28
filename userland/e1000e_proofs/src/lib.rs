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

//! Host-runnable proofs for the e1000e driver. The files of the driver are
//! included through `#[path]` and run unchanged against host memory and a
//! modelled register window (`nonos_devmodel`); `nonos_libc` is the shim in
//! `libc_shim`.

// The server loop allocates its buffers through `alloc`, as in the capsule.
extern crate alloc;

#[path = "../../capsule_driver_e1000e/src/constants/mod.rs"]
pub mod constants;
// Mounted from the src directory of the driver, so discover.rs finds its own
// `support` module beside it, as in the capsule.
#[path = "../../capsule_driver_e1000e/src"]
mod discover_dir {
    pub mod discover;
}
pub use discover_dir::discover;
#[path = "../../capsule_driver_e1000e/src/log/mod.rs"]
pub mod log;
#[path = "../../capsule_driver_e1000e/src/notice/mod.rs"]
pub mod notice;
#[path = "../../capsule_driver_e1000e/src/phy/mod.rs"]
pub mod phy;
#[path = "../../capsule_driver_e1000e/src/protocol/mod.rs"]
pub mod protocol;
#[path = "../../capsule_driver_e1000e/src/queue/mod.rs"]
pub mod queue;
pub mod regs;
#[path = "../../capsule_driver_e1000e/src/swflag/mod.rs"]
pub mod swflag;
#[path = "../../capsule_driver_e1000e/src/wait.rs"]
pub mod wait;

pub mod init;
pub mod server;
pub mod setup;

#[cfg(any(test, feature = "fuzzing"))]
#[path = "model/memory.rs"]
pub mod memory;
#[cfg(test)]
mod model;
#[cfg(any(test, feature = "fuzzing"))]
#[path = "tests/net_reader.rs"]
pub mod net_reader;
#[cfg(test)]
mod tests;

/// OP_RX_PACKET refuses a frame the reply buffer cannot hold before it
/// builds a reply, so no reply names bytes past the buffer (ledger H-12;
/// the behaviour is tested against the handler of e1000 in e1000_proofs).
#[cfg(test)]
#[test]
fn rx_packet_refuses_a_frame_the_reply_buffer_cannot_hold() {
    let src = include_str!("../../capsule_driver_e1000e/src/server/handlers/rx_packet.rs");
    let room = src
        .find("let room = tx.len().saturating_sub(RESP_HDR_LEN + STATUS_LEN + RX_PAYLOAD_PREFIX_LEN);")
        .expect("the room left for a frame");
    let refuse = src.find("if len == 0 || len as usize > room {").expect("the refusal");
    let copy = src.find("copy_nonoverlapping").expect("the copy");
    assert!(room < refuse && refuse < copy, "asked and refused before anything is copied");
}
