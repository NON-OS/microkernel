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

//! The pack: a build-time bundle of block trees with resolved links, page
//! titles, sections and a full-text index with prefix search.

mod cursor;
mod known;
mod links;
mod put;
mod read;
mod search;
mod terms;
mod walk;
mod write;

pub use cursor::Cursor;
pub use links::{resolve, Broken, Tree};
pub use put::put_blocks;
pub use read::{Pack, Page, Section};
pub use search::Found;
pub use terms::words;
pub use write::{build, PageIn, Problem};
