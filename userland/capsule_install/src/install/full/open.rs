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

/*
 * The first frame, then what it is not drawn with: this boot's verdict, the
 * image copied into memory and whether it runs from an installed NØNOS
 * (State::read_boot), then the frame again with them. The window gets the
 * same from its runner (App::after_first_frame); full screen this is the
 * only reader, and with no image Proofs never lists a disk.
 */

use crate::install::state::State;

pub fn open(state: &mut State, mut draw: impl FnMut(&State)) {
    draw(state);
    state.read_boot();
    draw(state);
}
