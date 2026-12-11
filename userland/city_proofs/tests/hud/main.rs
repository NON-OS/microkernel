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
//! The capsule heads-up display and timeline, mounted whole and painted over the
//! city as the capsule paints it: in each mode, with the legend, at the
//! sizes the window opens at, inside the frame, and written as pictures
//! when DEMO_SHOTS names a directory.

extern crate alloc;

mod agora_shots;
mod city;
mod keys;
#[path = "../../../demo_screen_proofs/tests/screens/png.rs"]
mod png;
mod shots;
mod street;
mod timeline;
