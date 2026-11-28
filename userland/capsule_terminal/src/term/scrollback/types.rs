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

use alloc::vec::Vec;

use nonos_vt::Term;

pub struct Scrollback {
    pub(super) capture: Option<Vec<Vec<u8>>>,
    /// The screen and its history.
    pub vt: Term,
    /// Output processing a tty does by default: a line feed also returns
    /// the carriage, since the shell and most programs end lines with `\n`
    /// alone. A program that turns output processing off gets bare feeds.
    pub onlcr: bool,
    /// The theme the palette was last taken from, as `choice::key` gives it.
    pub theme_of: Option<(u16, u32)>,
    /// Counts the writes that reached the screen, so a job's tick can tell
    /// whether it showed anything (jobs/pump_shown.rs).
    pub fed: u64,
}
