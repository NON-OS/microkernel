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

use nonos_app_skeleton::PaintBuffer;

use crate::install::state::State;
use crate::install::ui::frame::Body;
use crate::install::ui::{text, theme};

const SAID: [&str; 3] = [
    "NØNOS will take ownership of this computer's TPM.",
    "Another operating system will then need a TPM clear in the firmware settings to use it.",
    "A TPM clear will not lower NØNOS's rollback protection: the disk's record restores it.",
];

pub fn paint(_state: &State, fb: &mut PaintBuffer, b: Body) {
    let m = &b.m;
    let mut y = b.y;
    for line in SAID {
        text::line(fb, b.x, y, line, theme::FOREGROUND, m.body_px);
        y += m.line_h;
    }
    y += m.gap;
    text::line(fb, b.x, y, "Press Y to take ownership, or N to leave the TPM as it is.", theme::MUTED, m.body_px);
}
