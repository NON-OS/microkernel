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

//! The window a raise brings forward. The desktop shell grants a running
//! process the keyboard as it raises it (OP_FOCUS_GRANT); the window manager
//! focuses and raises that process's top window in the same step, as a press
//! does (press.rs), so the keys move with the stacking whatever the app does
//! with the focus frame after.

use crate::window::{Visibility, WindowTable};

/// The topmost shown window that takes focus among those `owns` names, as
/// (owner pid, window id); None when the process shows none (a minimised
/// one is brought back by its app, which then asks for the grant held).
pub fn granted_window(windows: &WindowTable, owns: impl Fn(u32) -> bool) -> Option<(u32, u32)> {
    windows
        .windows()
        .filter(|w| owns(w.owner_pid) && w.takes_focus() && w.visibility == Visibility::Visible)
        .max_by_key(|w| w.z)
        .map(|w| (w.owner_pid, w.window_id))
}
