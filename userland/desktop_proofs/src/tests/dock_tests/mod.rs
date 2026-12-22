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

//! The dock's rule, shown unless a full-screen window is up
//! (state/taskbar/dock_rule.rs), and the shell's window tracking when a
//! window's close never reaches it.

mod bounds;
mod first_open;
mod focus;
#[cfg(feature = "desktop-dock")]
mod focus_parts;
#[cfg(feature = "desktop-dock")]
mod focus_repaint;
mod forget;
#[cfg(feature = "desktop-dock")]
mod full_screen;
mod linux_run;
mod notices;
#[cfg(feature = "desktop-dock")]
mod part_frame;
#[cfg(feature = "desktop-dock")]
mod part_frame_owed;
#[cfg(feature = "desktop-dock")]
mod reveal;
mod rig;
mod run_window;
