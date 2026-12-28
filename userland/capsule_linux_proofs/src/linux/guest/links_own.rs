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

//! links_own.rs as a test runs it: the box paths a test says the running
//! closure's packages hold, through the shipped overlay, and none until it
//! says any, as a run of no package holds none.

use std::cell::RefCell;

thread_local! {
    static HELD: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

/// The running packages hold `paths` from here on.
pub fn hold(paths: &[&[u8]]) {
    HELD.with(|h| *h.borrow_mut() = paths.iter().map(|p| p.to_vec()).collect());
}

pub fn own() -> Vec<(Vec<u8>, Vec<u8>)> {
    super::links_box::overlay(&HELD.with(|h| h.borrow().clone()))
}
