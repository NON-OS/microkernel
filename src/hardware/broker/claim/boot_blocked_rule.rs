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

//! Which functions a claim is refused for after the boot DMA pass: the
//! claimed function, the one its DMA's requester id names (a VMD child's
//! VMD), every requester-id alias, and every member of its isolation
//! group. If any of them was kept out of every domain, the claim would put
//! that function's DMA into one, so the claim is refused. A chipset bridge
//! in the group or among the aliases (types/dma_plan.rs) is passed over:
//! its Bus Master is often fixed on, and the pass leaves it.

/// Segment, bus and devfn.
pub(super) type Key = (u16, u8, u8);

fn key0((bus, device, function): (u8, u8, u8)) -> Key {
    (0, bus, (device << 3) | (function & 7))
}

/// Aliases and group members are bus, device and function on segment 0,
/// where the isolation walk runs.
/// `chipset`: whether a key is a chipset bridge. The blocked function the
/// claim reaches first, if it reaches one.
pub(super) fn claim_refused(
    (own, requester): (Key, Key),
    aliases: &[(u8, u8, u8)],
    group: &[(u8, u8, u8)],
    blocked: impl Fn(Key) -> bool,
    chipset: impl Fn(Key) -> bool,
) -> Option<Key> {
    let reaches = |k: &Key| blocked(*k) && !chipset(*k);
    let near = [own, requester].into_iter().find(|&k| blocked(k));
    let far = aliases.iter().chain(group).map(|&a| key0(a)).find(reaches);
    near.or(far)
}
