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

//! `SphinxPacket`: a `SphinxHeader` and its payload bytes.

use crate::sphinx::header::SphinxHeader;
use alloc::vec::Vec;

/// A whole Sphinx packet: a 348-byte header and a 2065-byte payload.
pub struct SphinxPacket {
    pub header: SphinxHeader,
    pub payload: Vec<u8>,
}
