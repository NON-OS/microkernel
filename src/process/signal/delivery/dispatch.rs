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

use super::default::perform_default;
use crate::process::with_process_mut;

/// Take `signo` off `pid`'s pending set, with whatever was queued for it,
/// and perform its default action. The kernel installs no handlers and has
/// no call that would, so the default is the only action there is. Returns
/// whether a handler frame now waits to run, which is never.
pub fn dispatch_one(pid: u32, signo: u8) -> bool {
    let found = with_process_mut(pid, |pcb| {
        let mut sigs = pcb.signals.lock();
        if sigs.dequeue_signal(signo).is_none() {
            sigs.clear_pending(signo);
        }
    });
    if found.is_some() {
        perform_default(pid, signo);
    }
    false
}
