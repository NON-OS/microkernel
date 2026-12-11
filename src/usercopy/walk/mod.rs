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

//! The usercopy page-table walk: root, levels, steps and leaf lookup with
//! bounds and access checks, exposing `translate_read` and
//! `translate_write`.

mod access;
mod bounds;
mod leaf;
mod levels;
mod root;
mod step;

pub(super) use access::{translate_read, translate_write};
pub(super) use leaf::UserLeaf;
