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

//! The question, in the words the person answers: what taking ownership
//! does, what it costs another system, and why a clear does not undo
//! NØNOS's rollback protection.

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::theme::HINT;

use super::section::section;

const SAID: [(&str, &str); 3] = [
    (
        "Shall NØNOS take ownership of this computer's TPM?",
        "It holds the record that stops an older NØNOS from starting here. Until the TPM has an owner, any system that starts on this computer can delete that record.",
    ),
    (
        "What it costs",
        "Another operating system will then need a TPM clear in the firmware settings to use it.",
    ),
    (
        "After a TPM clear",
        "A clear will not lower NØNOS's rollback protection: the disk's record restores it.",
    ),
];

pub fn paint(cv: &mut Canvas) {
    let mut y = cv.l.body_y;
    for (head, text) in SAID {
        y = section(cv, y, head, text, HINT);
    }
}
