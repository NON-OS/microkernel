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

//! Loads as the gate and budget tests send them: from a launcher or from a
//! sender that is not one, under a budget the test holds.

use crate::fixtures::{path, put_artifacts, EXTS, NAME};
use crate::frame::{by_name_in, by_name_payload, frame, reply};
use crate::protocol::OP_LOAD_BY_NAME;
use crate::server::gate::Sender;
use crate::server::load_budget::{LoadBudget, LOAD_BUDGET};
use crate::syscall;

pub const MIB: usize = 1024 * 1024;
pub const LAUNCHER: Sender = Sender { pid: 50, sent_ms: 1234 };

/// A sender that is not a launcher unless the test holds `SpawnWindow` for it.
pub fn open(pid: u32) -> Sender {
    Sender { pid, sent_ms: 1234 }
}

pub fn load(sender: Sender, budget: &mut LoadBudget) -> Vec<u8> {
    syscall::reset(3);
    by_name_in(&frame(OP_LOAD_BY_NAME, &by_name_payload(0x18, &[])), sender, budget)
}

/// The reply of a load served, with the pid the load syscall answered.
pub fn served() -> Vec<u8> {
    reply(0, &3u32.to_le_bytes())
}

/// The four artifacts of NAME, the elf at `bytes`.
pub fn put_elf(bytes: usize) {
    put_artifacts(NAME, None);
    vfs_put(EXTS[0], bytes);
}

/// Artifact `ext` of NAME at `bytes`.
pub fn vfs_put(ext: &[u8], bytes: usize) {
    crate::clients::vfs::put(&path(NAME, ext), vec![0xE1; bytes]);
}

/// A full budget at `now_ms` charged down to `left` bytes.
pub fn left_at(now_ms: u64, left: u64) -> LoadBudget {
    let mut budget = LoadBudget::new();
    assert!(budget.charge(now_ms, LOAD_BUDGET - left));
    assert_eq!(budget.left(now_ms), left);
    budget
}
