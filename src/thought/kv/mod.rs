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

//! The working memory of a thought as pages, pure: which physical page backs
//! each of the logical pages of a thought, and how many thoughts share each
//! physical page. Fork shares every page and copies no byte; the first
//! write to a shared page gives the writer a page of its own and names the
//! one copy the caller makes; a page is free when nothing holds it. No
//! lock, no allocation past the page list of a thought, every loop bounded
//! by it, so the rule can be extracted whole and its isolation proved.

mod fork;
mod free;
mod types;
mod write;

pub use fork::fork;
pub use free::release;
pub use types::{Kv, KvError, PageId, Pool, MAX_SHARE};
pub use write::{append, write, Write};
