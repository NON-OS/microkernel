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

//! The screens of first-boot setup and the installer: one picture from edge
//! to edge, the text straight on it, a rail of steps, a column of content
//! and a line of keys. Every length comes from the layout of the canvas.

pub mod art;
pub mod canvas;
pub mod chrome;
pub mod commits;
pub mod facts;
pub mod field;
pub mod ink;
pub mod layout;
pub mod letters;
pub mod lines;
pub mod picture;
mod row;
pub mod row_bands;
pub mod rows;
pub mod scroll;
pub mod spots;
pub mod theme;
pub mod tick;
pub mod wrap;
