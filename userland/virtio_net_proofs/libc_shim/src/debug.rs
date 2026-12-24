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

//! The console: every line the driver logs, kept per thread so a test can
//! read back what the console would show.

use std::cell::RefCell;

thread_local! {
    static LOGGED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub mod slice {
    pub mod bytes {
        /// One console line, as the real call takes it.
        pub fn debug_line(l: &[u8]) -> i64 {
            super::super::LOGGED
                .with(|g| g.borrow_mut().push(String::from_utf8_lossy(l).into_owned()));
            l.len() as i64
        }
    }
}

/// Every line logged on this thread since the last take, in order,
/// newline included.
pub fn take_logged() -> Vec<String> {
    LOGGED.with(|l| core::mem::take(&mut *l.borrow_mut()))
}
