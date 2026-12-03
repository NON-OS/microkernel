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


//! A line ended with end_unkept goes to the console's unkept write alone,
//! never through the kept one whose bytes MkLogTail hands back.

use super::line::Line;
use super::print::{UNKEPT, WRITES};

#[test]
fn an_unkept_line_never_reaches_the_kept_write() {
    let marker = b"  Confirmation code: 482913";
    let mut l = Line::new();
    l.str(b"  Confirmation code: ").dec(482913);
    l.end_unkept();
    assert!(UNKEPT.lock().unwrap().iter().any(|w| w == marker));
    assert!(
        !WRITES.lock().unwrap().iter().any(|w| w.windows(6).any(|x| x == b"482913")),
        "the code went through the kept write"
    );
}
