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
//! The Agora: how one city meets another over Nym, with no accounts and no
//! servers. Addresses, the `NCTY` frames that fit one mixnet payload,
//! read-only visits proven by the seals of the visited log, and messages.

#![no_std]

extern crate alloc;

pub mod address;
mod agora;
mod bound;
pub mod carry;
mod decode;
mod encode;
pub mod frame;
mod inbound;
pub mod nym_says;
pub mod nymwire;
mod speak;
pub mod visit;

pub use address::{Address, ADDRESS_LEN};
pub use agora::{Agora, Note, Peer, Send, PEERS_MAX};
pub use decode::decode;
pub use frame::{Body, Frame, FrameError, MAX_FRAME, PART_MAX, RECORD_MAX, TEXT_MAX};
pub use inbound::{Outcome, Own};
pub use visit::{answer, Visit, HELD_MAX, PARTS_PER_ASK};
