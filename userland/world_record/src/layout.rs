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

//! The record fixed sizes and bounds.

pub const MAGIC: [u8; 4] = *b"NWLD";
pub const VERSION: u8 = 1;
/// What both signatures cover first, so a signature over a record is never
/// one over anything else the keys sign of the publisher.
pub const DOMAIN: &[u8; 16] = b"nonos.world.v1\0\0";

pub const ED25519_PUB: usize = 32;
pub const MLDSA65_PUB: usize = nonos_mldsa65::PUBLIC_LEN;
pub const ED25519_SIG: usize = 64;
pub const MLDSA65_SIG: usize = nonos_mldsa65::SIG_LEN;
/// magic 4, kind 1, version 1, zero 2, keys, seq 8, expiry 8, body length 4.
pub const HEAD: usize = 8 + ED25519_PUB + MLDSA65_PUB + 8 + 8 + 4;
pub const SIGS: usize = ED25519_SIG + MLDSA65_SIG;

/// The largest message of Nym (userland/capsule_net_nym, its reassembly cap).
pub const RECORD_MAX: usize = 512 * 1024;

pub const MACHINE_ID: usize = 32;
pub const NYM_ADDRESS: usize = 96;
pub const LISTING_ID: usize = 32;
/// A market id such as "linux.qwenchat".
pub const APP_ID_MAX: usize = 64;
pub const SHAPE_MAX: usize = 4096;

pub const HOUR_MS: u64 = 3_600_000;
/// The longest a HELLO lives: its Nym address may change after it.
pub const HELLO_LIFE_MS: u64 = 24 * HOUR_MS;
/// The longest a LISTING or TOMBSTONE lives before a higher seq renews it.
pub const LISTING_LIFE_MS: u64 = 30 * 24 * HOUR_MS;
