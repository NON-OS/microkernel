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

//! The menu-bar drop-downs: a row of titles that follows the focused app, and
//! the floating panel one opens.

mod action;
mod frame;
mod hit;
mod items;
mod keys;
mod menu;
mod metrics;
mod off_rows;
mod paint;
mod rows;
mod title_geom;

pub use action::MenuAction;
pub use frame::{frame, reach};
pub use hit::{lit, row_hit, title_hit};
pub use items::{action, focused};
pub use keys::{row_step, title_step};
pub use paint::{paint, paint_titles};
pub use title_geom::titles_right;
