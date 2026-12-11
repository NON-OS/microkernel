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

//! The documentation app core: Markdown parsed into blocks, heading anchors
//! for links and the outline, and the wrap of a block into lines a renderer
//! paints. `no_std` with `alloc`, no dependencies, so the same code runs in
//! `capsule_docs`, in `tools/docs_pack` and in host tests.

#![no_std]

extern crate alloc;

mod anchor;
mod block;
mod inline;
mod layout;
pub mod pack;
mod parse;
mod slug;

pub use anchor::anchors;
pub use block::{Block, Inline, ListItem};
pub use inline::parse_inline;
pub use layout::{wrap, Line, Run, Style};
pub use parse::parse;
pub use slug::{outline, slug, Heading};
