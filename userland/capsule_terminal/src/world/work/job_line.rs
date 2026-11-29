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

//! One job as the jobs board shows it, and how it stands.

use alloc::vec::Vec;

use crate::world::text::Ink;

/// One job as the board shows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct JobLine {
    /// The tab it runs in, from 0, and its number there.
    pub tab: usize,
    pub id: u32,
    pub cmd: Vec<u8>,
    pub running: bool,
    pub background: bool,
    /// The exit status of a job that ended.
    pub status: i32,
}

const GREEN: u32 = 0xff35_d07a;
const RED: u32 = 0xffe5_484d;

/// How a job stands, and its colour.
pub(super) fn standing(j: &JobLine, ink: &Ink) -> (alloc::string::String, u32) {
    match (j.running, j.background, j.status) {
        (true, true, _) => ("[running behind]".into(), ink.cyan),
        (true, false, _) => ("[running in front]".into(), ink.cyan),
        (false, _, 0) => ("[done]".into(), GREEN),
        (false, _, s) => (alloc::format!("[exit {s}]"), RED),
    }
}
