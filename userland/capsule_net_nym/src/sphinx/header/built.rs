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

//! `BuiltHeader`: the header with the per-hop payload keys and payload key seeds the
//! sender keeps.

use super::types::SphinxHeader;
use crate::sphinx::constants::{PAYLOAD_KEY_SEED_SIZE, PAYLOAD_KEY_SIZE};
use alloc::vec::Vec;

/// A header plus the per-hop payload keys the sender needs to lay the
/// matching onion layers. The keys never travel; each hop rederives its own.
///
/// The seeds are what a reply block hands over instead of keys: whoever
/// answers stretches them exactly as the hops do.
pub struct BuiltHeader {
    pub header: SphinxHeader,
    pub payload_keys: Vec<[u8; PAYLOAD_KEY_SIZE]>,
    pub payload_key_seeds: Vec<[u8; PAYLOAD_KEY_SEED_SIZE]>,
}
