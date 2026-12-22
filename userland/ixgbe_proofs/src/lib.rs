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

//! Host-runnable proofs for the ixgbe (82599, X540, X550) driver capsule.
//!
//! The driver's own files are compiled here through #[path], unmodified, over
//! the libc shim: descriptor parsing and encoding, the rings, the request
//! decode, LINKS decoding, and the reset, link-mode, MAC and queue sequences
//! against a register window in host memory, with a modelled part on a
//! second thread where a handshake needs one. QEMU has no ixgbe device, so
//! these are the only run the driver gets before real hardware.

// The server loop allocates its buffers through `alloc`, as in the capsule.
extern crate alloc;

#[path = "../../capsule_driver_ixgbe/src/bring/mod.rs"]
pub mod bring;
#[path = "../../capsule_driver_ixgbe/src/facts/mod.rs"]
pub mod facts;
#[path = "../../capsule_driver_ixgbe/src/link/mod.rs"]
pub mod link;
#[path = "../../capsule_driver_ixgbe/src/log/mod.rs"]
pub mod log;
#[path = "../../capsule_driver_ixgbe/src/protocol/mod.rs"]
pub mod protocol;
#[path = "../../capsule_driver_ixgbe/src/queue/mod.rs"]
pub mod queue;
#[path = "../../capsule_driver_ixgbe/src/regs.rs"]
pub mod regs;
#[cfg(test)]
pub mod server;
pub mod setup;
#[path = "../../capsule_driver_ixgbe/src/sizes/mod.rs"]
pub mod sizes;

#[cfg(any(test, feature = "fuzzing"))]
#[path = "tests/memory.rs"]
pub mod memory;
/// net.core's reading of a batch reply, which the batch tests hold to.
#[cfg(any(test, feature = "fuzzing"))]
#[path = "tests/net_reader.rs"]
pub mod net_reader;
#[cfg(test)]
mod tests;

/// OP_RX_PACKET refuses a frame the reply buffer cannot hold before it
/// builds a reply, so no reply names bytes past the buffer (ledger H-12;
/// the behaviour is tested against e1000's handler in e1000_proofs).
#[cfg(test)]
#[test]
fn rx_packet_refuses_a_frame_the_reply_buffer_cannot_hold() {
    let src = include_str!("../../capsule_driver_ixgbe/src/server/handlers/rx_packet.rs");
    let room = src
        .find("let room = tx.len().saturating_sub(RESP_HDR_LEN + STATUS_LEN + RX_PAYLOAD_PREFIX_LEN);")
        .expect("the room left for a frame");
    let refuse = src.find("if len == 0 || len as usize > room {").expect("the refusal");
    let copy = src.find("copy_nonoverlapping").expect("the copy");
    assert!(room < refuse && refuse < copy, "asked and refused before anything is copied");
}
