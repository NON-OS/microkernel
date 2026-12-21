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

//! The disk `remove` names by its word, chosen only when exactly one disk
//! answers to it (`the_one`), so a word two disks share erases neither.
//! Exit code 2 when none or several answer, with the reason printed.

use nonos_blk_client::{the_one, Disk};

pub fn pick(disks: &[Disk], word: &str) -> Result<usize, i32> {
    match the_one(disks.iter().map(|d| d.confirm_word()), word) {
        Ok(at) => Ok(at),
        Err(0) => {
            eprintln!("install: no disk answers to {word}; run `install` for the list");
            Err(2)
        }
        Err(n) => {
            eprintln!("install: {n} disks answer to {word}, so none is chosen; nothing written:");
            for d in disks.iter().filter(|d| d.confirm_word() == word) {
                eprintln!("  {}", super::list::line(d));
            }
            Err(2)
        }
    }
}
