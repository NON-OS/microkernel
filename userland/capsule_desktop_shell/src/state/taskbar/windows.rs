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

//! The app windows the window manager has said are open, by owner and window
//! id: the window of an app id is fixed in its manifest, so every instance of an
//! app opens a window with the same id, and only the pid tells them apart. An app
//! can have several (one per numbered instance), so the dock running mark
//! is "any window of this app is open", not the last event seen, so closing
//! a second terminal leaves the mark on while the first is still up.
//! The app a closing window belonged to is remembered from its open, since
//! the closing process may already be gone from the service registry.

use super::set_open::set_taskbar_open;
use super::types::{TaskbarState, TrackedWindow};

/// Cap on remembered windows; the instance tables of the kernel allow far fewer.
const TRACKED_MAX: usize = 64;

/// Record that `window_id`, owned by `pid`, of app `index` opened.
pub fn track_window_opened(state: &mut TaskbarState, window_id: u32, pid: u32, index: usize) {
    if index >= state.open.len() {
        return;
    }
    state.windows.retain(|w| !(w.window_id == window_id && w.pid == pid));
    if state.windows.len() >= TRACKED_MAX {
        state.windows.remove(0);
    }
    state.windows.push(TrackedWindow { window_id, pid, app: index as u8 });
    set_taskbar_open(state, index, true);
    super::expect::window_came(state, index);
}

/// Record that `pid` window `window_id` closed. Returns the app it belonged to, when the
/// shell saw it open. The app stays marked running while another of its
/// windows is open.
pub fn track_window_closed(state: &mut TaskbarState, pid: u32, window_id: u32) -> Option<usize> {
    let at = state.windows.iter().position(|w| w.window_id == window_id && w.pid == pid)?;
    let gone = state.windows.remove(at);
    let index = gone.app as usize;
    if !app_has_window(state, index) {
        set_taskbar_open(state, index, false);
    }
    Some(index)
}

/// Cap on windows kept after their process ended, to name their late close.
const FORGOTTEN_MAX: usize = 16;

/// Keep window `w`, forgotten as its process ended, until its close comes.
pub fn note_forgotten(state: &mut TaskbarState, w: TrackedWindow) {
    state.forgotten.retain(|f| !(f.window_id == w.window_id && f.pid == w.pid));
    if state.forgotten.len() >= FORGOTTEN_MAX {
        state.forgotten.remove(0);
    }
    state.forgotten.push(w);
}

/// The app of `pid` window `window_id` when it was forgotten as its process
/// ended, taken once: its close, come after, is named by it. A kill from the
/// Terminal or End in Processes ends the process first, so the shell finds it
/// gone before the window manager says the window closed.
pub fn take_forgotten(state: &mut TaskbarState, pid: u32, window_id: u32) -> Option<usize> {
    let at = state.forgotten.iter().position(|w| w.window_id == window_id && w.pid == pid)?;
    Some(state.forgotten.remove(at).app as usize)
}

/// The app of `pid` window `window_id`, when the shell saw it open. A
/// focus notice for a window the shell tracks is named from here, not by
/// asking the service registry for the instance names of each launcher app in
/// turn (up to 85 lookups on every click that moves the focus).
pub fn app_of_window(state: &TaskbarState, pid: u32, window_id: u32) -> Option<usize> {
    let w = state.windows.iter().find(|w| w.window_id == window_id && w.pid == pid)?;
    Some(w.app as usize)
}

/// Whether any window of app `index` is still open.
fn app_has_window(state: &TaskbarState, index: usize) -> bool {
    state.windows.iter().any(|w| w.app as usize == index)
}
