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

//! The line the shell says on serial after a review Post or Cancel.

use crate::state::review_words::{answered, said, NOT_POSTED};

#[test]
fn the_answer_is_said_on_the_serial_line_as_the_toast_words() {
    let line = said(&answered(b"linux.helix", Some(-5)));
    assert_eq!(line, b"[SHELL] Review not posted: the disk of this machine did not keep it\n");
    assert_eq!(said(NOT_POSTED), b"[SHELL] Review not posted\n");
}
