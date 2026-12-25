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

//! A program that does not keep to the rules of the desktop: a window
//! asking for a size far past the screen, one that never draws, one that
//! floods damage. Each is cut or passed over, the desktop goes on for every
//! other program in the same frame, and the window's own frame says what
//! is wrong in plain words (state/scene/watch.rs, state/flood.rs,
//! frame_pacer/window_note.rs).

mod drain_tests;
mod flood_sim;
mod flood_tests;
mod note_pixel_tests;
mod note_word_tests;
pub(crate) mod rig;
mod watch_tests;
