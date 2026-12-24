// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The art screens: full-bleed scenes with the text straight on them. A
//! screen is laid out in units, the pixels of a 1080 line display, and drawn
//! at the step that keeps its text readable on the display at hand. Each
//! draws only what its model holds (model.rs, setup.rs).

pub mod load;
pub mod menu;
pub mod setup;
mod sheet;

pub use sheet::{opening, Key, Look, Sheet, AMBER, CYAN, INK, MIN_H, MIN_W, PAPER, WHITE};
