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
//! A person: an agent on scaffolding, a visitor in the Agora, an idle
//! worker at the Hall. A head and a body in the colour of the agent, sized to
//! the zoom, standing with its feet at (x, y).

use super::frame::Frame;

pub fn figure(f: &mut Frame, x: i32, y: i32, hw: i32, c: u32) {
    let body = (hw / 4).max(2);
    f.rect(x, y - body, 2, body, c);
    f.rect(x, y - body - 3, 2, 2, c);
}
