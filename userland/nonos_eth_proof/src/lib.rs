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

//! Ethereum state read from a proof, not from a node: every node of a
//! Merkle Patricia proof must hash to the reference its parent holds, from
//! a root the caller already trusts down to the value or to the place it
//! is shown absent. A node that sent the proof can refuse to answer, but
//! cannot change what the answer says.

#![no_std]
#![deny(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

mod account;
mod error;
mod keccak;
mod nibbles;
mod node;
mod rlp;
mod slots;
mod trie;

pub use account::{account, storage, Account};
pub use error::ProofError;
pub use keccak::{keccak, EMPTY_ROOT};
pub use rlp::{list_items, next, single, Item};
pub use slots::{address_key, nested_slot, slot_after, vyper_slot};
pub use trie::{verify, MAX_NODES};
