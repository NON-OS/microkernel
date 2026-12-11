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

//! `encode_count`: builds a keyring count request, a header followed by the
//! caller pid.

use alloc::vec::Vec;

use super::header::header;
use crate::security::keyring_capsule::protocol::types::OP_COUNT;

pub(crate) fn encode_count(seq: u32, caller_pid: u32) -> Vec<u8> {
    let mut out = header(seq, OP_COUNT);
    out.extend_from_slice(&caller_pid.to_le_bytes());
    out
}
