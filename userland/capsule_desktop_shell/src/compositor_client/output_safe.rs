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

//! NCMP 0x0026 OUTPUT_SAFE: which outputs their driver lit on a safe mode,
//! a bit each, output 0 lowest (state/display_safe.rs).

use super::wire::call_payload_within;

const OP: u16 = 0x0026;
const TIMEOUT_MS: u64 = 300;

/// None when the compositor does not answer it.
pub fn output_safe(port: u32, request_id: u32) -> Option<u32> {
    let mut body = [0u8; 4];
    match call_payload_within(port, OP, request_id, &[], &mut body, TIMEOUT_MS) {
        Ok(0) => Some(u32::from_le_bytes(body)),
        _ => None,
    }
}
