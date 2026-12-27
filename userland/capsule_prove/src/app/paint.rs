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

//! Each step as a line, marked done, refused or under way, and what a key
//! does now. The floor is stated whether or not the machine meets it.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;

use super::floor::READY;
use super::manifest::{HEIGHT, WIDTH};
use super::state::{Line, Mark, Stage};

pub fn paint(fb: &mut PaintBuffer, log: &[Line], stage: Stage) {
    let r = roles();
    fb.clear(r.bg.argb());
    fb.fill_rect(0, 0, WIDTH, 4, r.accent.argb());
    fb.text_scaled(24, 22, b"Prove this device", r.accent.argb(), 2);
    let subtitle = b"An enrolled bootloader, kernel and device, without naming it";
    fb.text(24, 58, subtitle, r.muted.argb());
    for (i, line) in log.iter().enumerate() {
        let y = 92 + 24 * i as u32;
        let (mark, colour): (&[u8], u32) = match line.mark {
            Mark::Ok => (b"ok", r.ok.argb()),
            Mark::No => (b"no", r.danger.argb()),
            Mark::Note => (b"..", r.muted.argb()),
        };
        fb.text(24, y, mark, colour);
        fb.text(56, y, line.text.as_bytes(), r.text.argb());
    }
    let hint: &[u8] = match stage {
        Stage::Ready => READY,
        Stage::Running(_) => b"Working. Each step shows here as it ends.",
        Stage::Done => b"Saved. Enter proves again; Esc closes.",
        Stage::Refused => b"Nothing was proven. Enter starts again; Esc closes.",
    };
    fb.text(24, HEIGHT - 32, hint, r.quiet.argb());
}
