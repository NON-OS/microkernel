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

/// The generation, then 1 when `group` made the current entry, else 0.
pub fn run(clipboard: &Clipboard, req: &Request, group: u32, out: &mut [u8]) -> usize {
    let at = HDR_LEN + STATUS_LEN;
    out[at..at + 8].copy_from_slice(&clipboard.generation().to_le_bytes());
    let mine = u32::from(clipboard.copied_by(group));
    out[at + 8..at + 12].copy_from_slice(&mine.to_le_bytes());
    respond::with_payload(out, req, 0, 12)
}
