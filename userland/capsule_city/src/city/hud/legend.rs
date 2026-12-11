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
//! The legend: what each thing in the city is, shown on L.

use nonos_app_skeleton::PaintBuffer;

use super::style::*;

pub const LINES: [(u32, &str, &str); 9] = [
    (0xFFB4_AA98, "Building", "a file; it rises as it is written"),
    (0xFFD8_A452, "Scaffolding", "an agent at work on it"),
    (0xFFFF_D68A, "Lit windows", "its task's tests passing"),
    (0xFF8A_8088, "Cracks, smoke", "its task's tests failing"),
    (0xFFFF_F2B0, "Spark", "a call the kernel refused"),
    (0xFFFF_B347, "Power plant", "the model engine's load"),
    (0xFF5E_E0A0, "Ship", "a finished build, sealed with a receipt"),
    (0xFFD8_D0C4, "Town hall", "the owner's approvals and treasury"),
    (0xFF4F_D8E8, "Agora", "other cities met over Nym"),
];

pub fn paint(fb: &mut PaintBuffer) {
    let (w, h) = (380u32, PAD * 2 + 26 + 20 * LINES.len() as u32);
    let x = MARGIN;
    let y = fb.height.saturating_sub(h + MARGIN + 34 + super::slider::HEIGHT + 8);
    glass(fb, x, y, w, h);
    fb.text_ttf((x + PAD) as i32, (y + PAD) as i32, "What you are seeing", INK, BODY);
    for (i, (c, name, says)) in LINES.iter().enumerate() {
        let ry = y + PAD + 26 + i as u32 * 20;
        dot(fb, x + PAD, ry + 4, *c);
        fb.text_ttf((x + PAD + 16) as i32, ry as i32, name, INK, SMALL);
        fb.text_ttf((x + PAD + 120) as i32, ry as i32, says, MUTED, SMALL);
    }
}
