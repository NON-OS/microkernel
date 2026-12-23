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
//! that function's DMA into one, so the claim is refused.

/// Segment, bus and devfn.
pub type Key = (u16, u8, u8);

fn key0((bus, device, function): (u8, u8, u8)) -> Key {
    (0, bus, (device << 3) | (function & 7))
}

/// Aliases and group members are bus, device and function on segment 0,
/// where the isolation walk runs.
pub fn claim_refused<F: Fn(Key) -> bool>(
    own: Key,
    requester: Key,
    aliases: &[(u8, u8, u8)],
    group: &[(u8, u8, u8)],
    blocked: F,
) -> bool {
    blocked(own)
        || blocked(requester)
        || aliases.iter().any(|&a| blocked(key0(a)))
        || group.iter().any(|&m| blocked(key0(m)))
}
