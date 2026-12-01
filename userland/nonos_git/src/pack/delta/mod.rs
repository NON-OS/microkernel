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
//! Applying a delta to its base, and making one.
//!
//! A delta is the base size, the target size, then instructions: a byte with
//! the top bit set copies a run out of the base, one without inserts literal
//! bytes that follow it.

mod apply;
mod copy;
mod encode;
mod size;

pub use apply::apply;
pub use encode::encode;
