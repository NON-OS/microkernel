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

//! NPSB1, the proof bundle of one machine, framed and checked for shape.
//!
//! All words little endian:
//!
//! ```text
//! "NPSB1" | version u16 = 1 | flags u16 = 0 | nonce [32] | n u16
//! n entries: kind u16 | len u32 | len bytes
//! sha256 [32] of every byte before it
//! ```
//!
//! The entries run in kind order: exactly one device statement, at most one
//! isolation container, then the capsule trailers. The device and isolation
//! entries are proofs; the capsule entries are reported, since no STARK covers
//! the running capsule set as a whole. The nonce is the verifier challenge the
//! bundle answers. The digest is integrity only, with no authority: trust
//! comes from the proven entries. This crate checks the frame only: it
//! verifies no proof and does not say where a statement binds the nonce.

#![cfg_attr(not(test), no_std)]

mod frame;
mod kind;
mod parse;
mod refusal;
mod write;

#[cfg(test)]
mod tests;

pub use kind::Kind;
pub use parse::{parse, Bundle, Entries, Entry};
pub use refusal::Refusal;
pub use write::{encoded_len, write};

pub const MAGIC: &[u8; 5] = b"NPSB1";
pub const VERSION: u16 = 1;
pub const NONCE_BYTES: usize = 32;
pub const DIGEST_BYTES: usize = 32;
/// Magic, version, flags, nonce and count.
pub const HEAD: usize = NONCE_AT + NONCE_BYTES + 2;
/// Where the version, the flags and the nonce start.
pub const VERSION_AT: usize = MAGIC.len();
pub const FLAGS_AT: usize = VERSION_AT + 2;
pub const NONCE_AT: usize = FLAGS_AT + 2;
/// Kind and length before each entry.
pub const ENTRY_HEAD: usize = 2 + 4;
/// The device statement, one isolation container and 254 trailers.
pub const MAX_ENTRIES: usize = 256;
/// The whole file, digest included.
pub const MAX_BYTES: usize = 4 << 20;
