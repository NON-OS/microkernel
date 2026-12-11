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

//! The developer key that signed an app built on this machine, named as
//! the trust prompt of the desktop shell names it: BLAKE3-256 of the 32-byte
//! Ed25519 key, in lowercase hex, split in groups of four as
//! `nonos_market_proto::key_id` spells it for both.

use alloc::string::String;

use nonos_market_proto::key_id::grouped;

use super::source::Source;

pub const LABEL: &str = "Developer key";

/// The id as the card says it, a space between groups of four, or None for
/// a listing not built on this machine.
pub fn shown(listing_id: &[u8], key: &[u8; 32]) -> Option<String> {
    if Source::of(listing_id) != Source::Community {
        return None;
    }
    Some(grouped(blake3::hash(key).as_bytes()))
}
