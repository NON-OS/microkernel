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

//! `MkDebug` for the libc heap on the host: each line the heap says is kept,
//! in order, for a test to read (heap/failed.rs).

pub mod bytes {
    use std::sync::Mutex;

    static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

    pub fn debug_line(line: &[u8]) -> i64 {
        LINES.lock().unwrap().push(String::from_utf8_lossy(line).into_owned());
        line.len() as i64
    }

    /// Every line said since the last call, taken.
    pub fn said() -> Vec<String> {
        core::mem::take(&mut *LINES.lock().unwrap())
    }
}
