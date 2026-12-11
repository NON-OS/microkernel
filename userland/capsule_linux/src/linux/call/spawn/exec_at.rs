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
//! `execveat`: execve of a name against a directory descriptor, or of an
//! open file (file/meta/exec_target.rs).

use crate::linux::abi::errno;
use crate::linux::guest::Guest;
use crate::linux::serve::Answer;

use super::exec::{exec_named, refused};

pub fn execveat(guest: &mut Guest, pid: u32, a: [u64; 6]) -> Answer {
    if let Some(no) = refused(guest, "execveat") {
        return no;
    }
    match crate::linux::file::exec_target(guest, a[0], a[1], a[4]) {
        Ok(name) => exec_named(guest, pid, &name, a[2], a[3]),
        Err(e) => Answer::value(errno::fail(e)),
    }
}
