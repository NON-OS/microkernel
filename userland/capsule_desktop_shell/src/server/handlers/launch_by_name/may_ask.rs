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
//! Who may ask the shell for its launch list or a launch (OP_LAUNCH_LIST,
//! OP_LAUNCH): a live Terminal process that holds a window on this desktop.
//! A process with no window, a headless nsh session among them, is refused,
//! as is any other process with a window. Pid 0 is the kernel's, never a
//! Terminal's, and is refused before anything else is looked at.

/// `windows` are the pids holding a window here, `terminal` says whether
/// a pid is a live Terminal instance.
pub fn may_ask(
    sender: u32,
    mut windows: impl Iterator<Item = u32>,
    terminal: impl FnOnce(u32) -> bool,
) -> bool {
    sender != 0 && windows.any(|pid| pid == sender) && terminal(sender)
}
