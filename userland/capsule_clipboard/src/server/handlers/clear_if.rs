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


use crate::protocol::{Request, E_ACCES, E_INVAL, E_STALE};
use crate::server::respond;
use crate::state::Clipboard;

/// Clear the entry `group` copied, while it is still generation `payload`.
/// A caller that did not copy it is refused; a newer entry is kept.
pub fn run(clipboard: &mut Clipboard, req: &Request, group: u32, payload: &[u8], out: &mut [u8], now_ms: u64) -> usize {
    let Ok(raw) = <[u8; 8]>::try_from(payload) else {
        return respond::status(out, req, E_INVAL);
    };
    if !clipboard.copied_by(group) {
        return respond::status(out, req, E_ACCES);
    }
    if clipboard.generation() != u64::from_le_bytes(raw) {
        return respond::status(out, req, E_STALE);
    }
    clipboard.clear();
    clipboard.touch(now_ms);
    respond::status(out, req, 0)
}
