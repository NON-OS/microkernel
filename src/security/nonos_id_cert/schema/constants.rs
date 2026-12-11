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

//! NONOS ID certificate limits: schema version, ID and key id lengths, and
//! maximum globs, glob length, metadata, publisher keys and signatures.

pub const ID_CERT_SCHEMA_VERSION: u16 = 2;
pub const NONOS_ID_LEN: usize = 32;
pub const PUBLISHER_KEY_ID_LEN: usize = 16;
pub const MAX_NAMESPACE_GLOBS: usize = 8;
pub const MAX_NAMESPACE_GLOB_LEN: usize = 96;
pub const MAX_METADATA_LEN: usize = 256;
pub const MAX_PUBLISHER_KEYS: usize = 4;
pub const MAX_KEYS_PER_ALG: usize = 2;
pub const MAX_TRUST_ANCHOR_SIGNATURES: usize = 4;
