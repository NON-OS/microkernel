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

//! What the driver left out, counted: never which key or what a report held.

use crate::input::drop_run::DropRun;

/// Counts since the relay opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Breaks in the sequence of the records.
    pub gaps: u32,
    /// Records or reports out of form.
    pub refused: u32,
    /// Interfaces with no keys to read, or a descriptor that cannot be.
    pub ignored: u32,
    /// Reports of an interface this driver does not read.
    pub unknown: u32,
}

/// Reports of the trackpad with an event the kernel did not take, since the
/// driver started, and the run of them going on.
#[derive(Default)]
pub struct Posts {
    pub post_failures: u64,
    pub drops: DropRun,
    /// The buttons let go of which the kernel was not yet told, button 1 in
    /// bit 0 (click.rs).
    pub release_owed: u8,
}

pub fn one_more(count: &mut u32) {
    *count = count.saturating_add(1);
}
