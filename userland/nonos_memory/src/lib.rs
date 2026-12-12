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
//! Memory with walls, the record store (docs/roadmap/memory.md).
//!
//! Every memory record carries a label, the capability that covers it, and
//! is sealed with ChaCha20-Poly1305 (`nonos_seal`) under a key of its own.
//! The keys live in a [`KeyTable`], one partition per label. A record key is
//! random, from the caller, and never derived: a key derived from one that is
//! kept could be derived again, so erasing it would make nothing unreadable.
//! [`KeyTable::forget`] and [`KeyTable::forget_label`] erase the only copy,
//! and the sealed record then opens under no key that remains.
//!
//! An amnesic session holds its keys in [`KeyTable::amnesic`], which
//! [`seal_table`] refuses: no key of the session can reach a disk, so a
//! record it sealed opens under nothing once the table is dropped.
//!
//! A [`Store`] keeps the sealed records and a word index in one partition
//! per label, and [`Store::recall`] ranks only the partitions of the labels
//! the caller is granted. [`Store::image`] gives its sealed records for a
//! disk, and [`Store::load`] opens them again under the key table.
//!
//! The crate draws no randomness of its own; the capsule hands in the
//! randomness of the TPM, and an all-zero key or nonce is refused as dead.

#![no_std]

extern crate alloc;

mod encode;
mod error;
mod image;
mod keys;
mod label;
mod part;
mod recall;
mod record;
mod sealed;
mod store;
mod wipe;

pub use error::MemoryError;
pub use keys::KeyTable;
pub use label::{Label, RecordId};
pub use recall::Hit;
pub use record::{open, seal, Header, HEADER_LEN, OVERHEAD};
pub use sealed::{open_table, seal_table, Opened, TABLE_RECORD};
pub use store::Store;

#[cfg(test)]
mod tests;
