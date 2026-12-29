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

//! How much heap the shell may grow to.

/// The bytes of one frame of a 3840 by 2160 output, 4 to a pixel: the
/// largest a single output shows (render/whole_frame.rs draws into one).
pub const FRAME_4K: usize = 3840 * 2160 * 4;

/// The shell lived in the 16 MiB default until frames were drawn off
/// screen; the desk and the chrome each keep one back frame beside that.
/// At 4K the default refused every back frame, so each paint fell back to
/// drawing on the surface and the blinking that fixes came back. The heap
/// grows as blocks need it, so a smaller output maps no more than before.
pub const SHELL_HEAP: usize = 16 * 1024 * 1024 + 2 * FRAME_4K;

/// What the shell maps first when its usual start is refused: enough for
/// setup and for the plain refusal it puts on the screen when the memory
/// for the desktop is short (setup/short_rule.rs). The heap grows to
/// SHELL_HEAP as before once memory is there.
pub const SHORT_START: usize = 2 * 1024 * 1024;
