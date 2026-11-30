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

use crate::protocol::{Request, HDR_LEN, STATUS_LEN};
use crate::server::respond;
use crate::state::Clipboard;

/// The clipboard's generation now, and whether `sender_pid`'s own copy or
/// clear is the one that set it: 8 bytes generation (little-endian), then
/// one byte, 1 if `sender_pid` made it, 0 otherwise.
pub fn run(clipboard: &Clipboard, req: &Request, sender_pid: u32, out: &mut [u8]) -> usize {
    let (generation, mine) = clipboard.generation_for(sender_pid);
    let base = HDR_LEN + STATUS_LEN;
    out[base..base + 8].copy_from_slice(&generation.to_le_bytes());
    out[base + 8] = u8::from(mine);
    respond::with_payload(out, req, 0, 9)
}
