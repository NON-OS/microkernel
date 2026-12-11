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

//! Capsule pieces linked into the kernel. The link places each piece in its
//! own input section `.nonos.capsule.<stem>.<piece>` at the end of `.rodata`
//! (linker.ld), between `__nonos_capsule_<stem>_<piece>_start` and `_end`,
//! and the run of them between `__nonos_capsules_start` and `_end`. Each
//! the symbols of the piece are strong undefined references here, so a kernel linked
//! without a piece fails to link, naming it. A slice of a piece is made only
//! in `Blob::bytes`, after `span` has held its symbols to the bounds of the run.

mod blob;
mod link;
mod span;

pub use blob::Blob;
pub use span::{span, BlobFault};
