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

//! Re-exports the PIC mask operations: per-line `mask` and `unmask`, and
//! bulk `mask_all`, `get_masks` and `set_masks`.

pub(crate) use super::mask_bulk::mask_all_internal;
pub use super::mask_bulk::{get_masks, mask_all, set_masks};
pub use super::mask_ops::{mask, unmask};
