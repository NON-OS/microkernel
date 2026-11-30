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

//! OP_RECV: the next frame a capturing socket has not read, and how many
//! it missed.

use alloc::vec;

use nonos_raw_wire::*;

use super::helpers::holds;
use super::{Served, RAW_NET_CAPTURE};

pub(super) fn recv(
    s: &mut Served,
    sender: u32,
    body: &[u8],
    now: u64,
) -> (i32, alloc::vec::Vec<u8>) {
    let Some(h) = u32_at(body, 0).filter(|_| body.len() == 4) else { return (E_BAD, vec![]) };
    let Some(c) = s.clients.get(h, sender, now).filter(|c| c.capture) else {
        return (E_HANDLE, vec![]);
    };
    if !holds(sender, RAW_NET_CAPTURE, "RECV") {
        return (E_PERM, vec![]);
    }
    let Some((missed, frame)) = s.ring.take(&mut c.cursor) else { return (E_AGAIN, vec![]) };
    let mut out = (u32::try_from(missed).unwrap_or(u32::MAX)).to_le_bytes().to_vec();
    out.extend_from_slice(frame);
    (E_OK, out)
}
