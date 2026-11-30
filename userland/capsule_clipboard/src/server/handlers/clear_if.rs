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

use crate::protocol::{Request, E_BAD_LEN};
use crate::server::respond;
use crate::state::Clipboard;

/// Clears only while the clipboard is still at the generation the payload
/// names (8 bytes, little-endian): a caller's own copy or clear that
/// nothing has replaced since. Status 0 either way; a generation that no
/// longer matches is not an error, just a clear that does not happen.
pub fn run(clipboard: &mut Clipboard, req: &Request, payload: &[u8], out: &mut [u8], now_ms: u64) -> usize {
    if payload.len() < 8 {
        return respond::status(out, req, E_BAD_LEN);
    }
    let Ok(at_generation) = payload[..8].try_into().map(u64::from_le_bytes) else {
        return respond::status(out, req, E_BAD_LEN);
    };
    if clipboard.clear_if(at_generation) {
        clipboard.touch(now_ms);
    }
    respond::status(out, req, 0)
}
