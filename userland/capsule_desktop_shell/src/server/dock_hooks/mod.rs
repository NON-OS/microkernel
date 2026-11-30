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

//! The dock's and the Launchpad's hooks into the shell's loop and input: the
//! real ones with the dock (`on_loop.rs`, `on_input.rs`), and with none the
//! same calls doing nothing (`off.rs`), so the loop and the input handlers
//! call them alike in either build.

#[cfg(not(feature = "desktop-dock"))]
mod off;
#[cfg(feature = "desktop-dock")]
mod on_input;
#[cfg(feature = "desktop-dock")]
mod on_loop;

#[cfg(not(feature = "desktop-dock"))]
pub use off::*;
#[cfg(feature = "desktop-dock")]
pub use on_input::{bar_press, foot_press, hover, reveal, wheel};
#[cfg(feature = "desktop-dock")]
pub use on_loop::{expire, full_screen, is_dock_window, sync};
