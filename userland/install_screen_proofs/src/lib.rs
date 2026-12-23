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

//! The installer capsule's modules as they are, under the path its files
//! name each other by, but for its entry point and the full-screen loop.

extern crate alloc;

/// The compositor rule the display list is made with (displays.rs).
#[path = "../../compositor/src/setup/canvas_scale.rs"]
pub mod canvas_scale;
#[path = "../../setup_layout_proofs/src/displays.rs"]
pub mod displays;
pub mod install;
