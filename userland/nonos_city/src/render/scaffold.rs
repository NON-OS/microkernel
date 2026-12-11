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
//! Scaffolding round a building being written: poles at its two outer
//! corners and a deck every five pixels following its eaves.

use super::frame::Frame;
use super::palette::SCAFFOLD;
use super::prism::{eave, Prism};

pub fn scaffold(f: &mut Frame, p: &Prism) {
    let (x0, x1) = (p.cx - p.a - 1, p.cx + p.a);
    for x in [x0, x1] {
        let top = eave(p, x - p.cx);
        f.vspan(x, top - 2, top + p.h + 1, SCAFFOLD);
    }
    let mut y = 0;
    while y <= p.h {
        for dx in -p.a - 1..p.a + 1 {
            f.put(p.cx + dx, eave(p, dx) + y, SCAFFOLD);
        }
        y += 5;
    }
}
