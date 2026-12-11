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
//! Who may name a slot: the client that enabled it, as driver.xhci0
//! Who may address a device below a hub. A routed address names a root
//! port and, for a slower device, the high-speed hub whose TT it uses; the
//! front checked only that the caller held the slot being addressed, so a
//! client could address a device below a hub another client held
//! (NKA-2026-108). As the park gate of the xhci host does, the caller must now
//! hold a slot on the named root port, the hub or a device it addressed
//! below it, and the TT hub it names.

use super::front::{Bind, Front};
use super::hc::Hc;

/// Byte of a routed body naming the slot of the TT hub, 0 for none.
const TT_SLOT_AT: usize = 7;

/// Whether `pid` may make the routed request `body`.
pub fn routed_admits<H: Hc>(f: &Front<H>, pid: u32, body: &[u8]) -> bool {
    let Some(&port) = body.get(1) else { return false };
    let holds = |at: usize| f.bound.get(at).is_some_and(|b| *b != Bind::Free) && f.owner.get(at) == Some(&pid);
    let on_port = port != 0 && (0..f.port.len()).any(|at| holds(at) && f.port[at] == port);
    let tt = body.get(TT_SLOT_AT).copied().unwrap_or(0);
    on_port && (tt == 0 || holds(usize::from(tt) - 1))
}
