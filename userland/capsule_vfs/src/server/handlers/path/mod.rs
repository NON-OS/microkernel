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

mod is_read_only;
mod normalize;
mod normalize_to_buffer;

pub(crate) use is_read_only::never_staged;
pub(super) use is_read_only::{encloses_read_only, is_read_only};
pub(crate) use normalize::normalize;
pub(crate) use normalize_to_buffer::normalize_to_buffer;
