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

//! The serial console: port setup, column tracking, whole-line writes,
//! fatal output, the kept tail and the print helpers.

mod cap_deny;
mod cap_deny_line;
mod cap_deny_repeat;
pub mod column;
pub mod core;
pub mod fatal;
mod init;
pub mod line;
mod line_who;
mod lock_phase;
pub mod print;

pub mod tail;
mod who;

pub use cap_deny::cap_deny;
pub(crate) use core::{quiet, speak};
pub use init::init;
pub use line::Line;
pub use print::{line, line_unkept, passthrough, print, println};

/// A process name as the console shows it (who.rs).
pub(crate) fn shown_name(name: &[u8]) -> &[u8] {
    who::shown(name, cfg!(feature = "capsule-serial-debug"))
}
