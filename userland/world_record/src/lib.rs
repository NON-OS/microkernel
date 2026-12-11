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

//! The records of the world (docs/roadmap/world.md): what a publisher sends,
//! how a machine checks it, the rules the store of a machine keeps, and the
//! range-based reconciliation two machines run to agree on a set.
//!
//! ```text
//!   "NWLD" kind version 0 0 | ed25519 key 32 | ML-DSA-65 key 1952
//!   | seq u64 | expiry ms u64 | body length u32 | body
//!   | ed25519 signature 64 | ML-DSA-65 signature 3309
//! ```
//!
//! Both signatures cover DOMAIN followed by every byte before them. A
//! record is decoded only within its bounds, and is taken only once both
//! signatures, its expiry and, for a LISTING, its id against its
//! the key of publisher are checked. The receipt and the bond of the publisher are
//! checked by the capsule that keeps the store, which can read them.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod decode;
pub mod encode;
pub mod error;
pub mod layout;
pub mod listing_id;
pub mod recon;
pub mod record;
pub mod store;
mod store_rules;
pub mod verify;
mod wire;

#[cfg(feature = "testing")]
pub mod testing;

pub use error::Error;
pub use record::{Body, Kind, Publisher, Record};
