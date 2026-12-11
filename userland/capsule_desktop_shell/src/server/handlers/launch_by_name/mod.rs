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

//! A Terminal asking the shell, by name, for an app to open: the list of what
//! can be opened (OP_LAUNCH_LIST) and the opening (OP_LAUNCH), as
//! nonos_launch_proto lays them out. The launch goes through the paths the
//! menus and the Launchpad take: a window of the app raised when it has one,
//! the app opened when it has none, the command of a tool handed to a Terminal,
//! and the consent of an installed app asked on the screen.
//!
//! Only a Terminal process with a window on this desktop is answered: the
//! pid the kernel stamps on the request is one of the Terminal instances
//! and owns a window the window manager has told the shell of. Anyone else,
//! a headless nsh session included, is refused with E_PERM.

mod entries;
mod installed;
mod launch;
mod list;
mod may_ask;
pub(crate) mod sender;
mod targets;

pub use launch::handle as launch;
pub use list::handle as list;
