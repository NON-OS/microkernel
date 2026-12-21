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

pub const OP_HEALTHCHECK: u16 = 1;
pub const OP_INSTALL: u16 = 2;
/// Retired (`retired.rs`): refused, never reused.
pub const OP_LOAD_FROM_STORE: u16 = 3;
pub const OP_LOAD_BY_NAME: u16 = 4;
pub const OP_LIST_INSTALLED: u16 = 5;
pub const OP_PKG_QUERY: u16 = 6;
pub const OP_PKG_COMMIT: u16 = 7;
pub const OP_PKG_REMOVE: u16 = 8;
/// How the sender's last load of a name ended (`server/outcomes.rs`).
pub const OP_LOAD_OUTCOME: u16 = 9;

// 0x1_0000_001A; must stay unique across every capsule's reply inbox
// (0x1_0000_0011 collided with the NVMe driver on full-gui, then
// 0x1_0000_0018 collided with the rtl8821ce driver). The kernel-side
// REPLY_INBOX must stay "endpoint." + this value in decimal.
pub const KERNEL_REPLY_ENDPOINT: u64 = 0x1_0000_001A;

pub(super) const HDR_LEN: usize = 8;

pub const EINVAL: i32 = -22;
/// No outcome kept for that load.
pub const ENOENT: i32 = -2;
/// A sender without the right an op needs (`server/gate.rs`).
pub const EPERM: i32 = -1;
/// A load past the read budget of this second (`server/load_budget.rs`).
pub const EAGAIN: i32 = -11;

pub struct Request<'a> {
    pub seq: u32,
    pub op: u16,
    pub payload: &'a [u8],
}
