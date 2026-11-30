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

//! OP_CLOSE: the socket goes, and with the last one the band's mark.

use alloc::vec;

use nonos_raw_wire::*;

use super::helpers::band;
use super::Served;

pub(super) fn close(s: &mut Served, sender: u32, body: &[u8]) -> (i32, alloc::vec::Vec<u8>) {
    let Some(h) = u32_at(body, 0).filter(|_| body.len() == 4) else { return (E_BAD, vec![]) };
    if !s.clients.close(h, sender) {
        return (E_HANDLE, vec![]);
    }
    if !s.clients.any() {
        band(false);
        s.lit = false;
    }
    (E_OK, vec![])
}
