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

//! The v5 trailer, `NZKPATH2`: membership checked natively, with no proof.
//! `path.rs` holds the layout, the slot-bound leaf and the gate; `encode.rs`
//! writes the trailer from an enrolled tree.

#[cfg(any(feature = "alloc", test))]
mod encode;
mod path;

#[cfg(any(feature = "alloc", test))]
pub use encode::encode_v5;
pub use path::{leaf_at, root_of_v5, slot_of, verify_v5, DEPTH_V5, LEN_V5, MAGIC_V5};
