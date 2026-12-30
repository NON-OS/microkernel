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

//! Asking the store to write the kept settings now (OP_KEEP), as Power Off
//! does before the disks settle.

use nonos_policy_proto::{IPC_PAYLOAD_MAX, OP_KEEP};

use crate::call::call_within;

/// How long the write may take: the few vfs calls of one small record.
pub const KEEP_WAIT_MS: u64 = 3_000;

/// Whether the store at `port` says the disk holds every change.
pub fn keep_now(port: u32) -> bool {
    let mut rx = [0u8; IPC_PAYLOAD_MAX];
    call_within(port, OP_KEEP, 0, 0, &mut rx, KEEP_WAIT_MS).is_some()
}
