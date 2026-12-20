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

//! The serial line `app_choice` prints through, kept per test thread so a
//! test reads back what the kernel would have printed.

pub mod serial {
    use std::cell::RefCell;

    thread_local! {
        static LAST: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    #[derive(Default)]
    pub struct Line(Vec<u8>);

    impl Line {
        pub fn new() -> Line {
            Line(Vec::new())
        }
        pub fn str(&mut self, s: &[u8]) -> &mut Line {
            self.0.extend_from_slice(s);
            self
        }
        pub fn end(&mut self) {
            LAST.with(|l| *l.borrow_mut() = core::mem::take(&mut self.0));
        }
    }

    /// The last line ended on this thread.
    pub fn last() -> Vec<u8> {
        LAST.with(|l| l.borrow().clone())
    }
}
