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

//! What the inboxes hold, for the stuck line of a development kernel
//! (process/stuck): the oldest message of each owned inbox, how many wait,
//! and its name. The answers of calls and the output a capsule printed are
//! passed over: neither is a request its owner left unread.
//! Only tried, never waited for: it runs from the timer of the boot CPU.

use super::answers_name::is_answers;
use super::output_name::is_output;
use super::registry::REGISTRY;

/// For each inbox a process owns: its owner, when its oldest message came
/// (ms), how many wait, and its name. An inbox busy right now is passed over.
pub fn each_waiting(mut f: impl FnMut(u32, u64, usize, &str)) {
    let Some(reg) = REGISTRY.try_read() else { return };
    for (name, inbox) in reg.map.iter() {
        let owner = inbox.owner();
        if owner == super::registry::KERNEL_OWNER || is_answers(name) || is_output(name) {
            continue;
        }
        if let Some((oldest, len)) = inbox.try_oldest() {
            f(owner, oldest, len, name);
        }
    }
}
