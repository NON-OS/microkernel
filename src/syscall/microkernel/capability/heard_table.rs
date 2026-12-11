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

//! The kernel table of who has heard from whom (`heard.rs`), keyed by
//! thread group: a receive notes its sender, teardown forgets the pid.

use spin::Mutex;

use super::heard::Heard;

static HEARD: Mutex<Heard> = Mutex::new(Heard::new());

fn group(pid: u32) -> u32 {
    crate::process::with_process(pid, |p| p.thread_group_id()).unwrap_or(pid)
}

/// The process of `receiver` took a message from the process of `sender`.
pub(crate) fn note(receiver: u32, sender: u32) {
    if sender == 0 {
        return;
    }
    let (r, s) = (group(receiver), group(sender));
    crate::smp::lock_responsive(&HEARD).note(r, s);
}

pub(crate) fn heard(receiver: u32, sender: u32) -> bool {
    let (r, s) = (group(receiver), group(sender));
    crate::smp::lock_responsive(&HEARD).heard(r, s)
}

pub(crate) fn forget(pid: u32) {
    crate::smp::lock_responsive(&HEARD).forget(pid);
}
