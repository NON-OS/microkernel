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

//! What nonos.prove.fetch answers about a receipt, in the words of the person.
//! The numbers are the fetch wire (nonos_proof_abi::wire::fetch), held to
//! it where the capsule builds (send.rs), so a change there fails the build.

pub const NO_RELAY: i32 = -1201;
pub const ROUTE: i32 = -1203;
pub const RELAY: i32 = -1206;
pub const NOT_APPROVED: i32 = -1207;
pub const NOT_RECEIPT: i32 = -1208;
pub const EPERM: i32 = -1;
pub const EBUSY: i32 = -16;
pub const EINVAL: i32 = -22;

/// The stages of STATUS for a receipt: being carried, carried, or not.
pub const UPLOADING: u8 = 1;
pub const HELD: u8 = 3;
pub const FAILED: u8 = 4;

/// Why the receipt did not leave, for a status fetch named.
pub fn words(status: i32) -> &'static str {
    match status {
        NO_RELAY => "no relay is set for receipts yet, so nothing left the machine",
        ROUTE => "the network is not on Nym or Tor, so nothing left the machine",
        RELAY => "the relay did not take the receipt in time",
        NOT_APPROVED => "the code was not approved for this receipt, so nothing was sent",
        NOT_RECEIPT => "the carrier did not take the bytes as a receipt",
        EPERM => "the carrier would not take the receipt from this program",
        EBUSY => "the carrier is busy with another transfer; try again",
        EINVAL => "the carrier refused the receipt's chunks",
        _ => "the carrier refused the receipt",
    }
}
