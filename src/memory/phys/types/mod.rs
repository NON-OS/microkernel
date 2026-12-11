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

//! The physical allocator types: `AllocatorState`, `AllocFlags`, `Frame`
//! and `PhysFrame` with conversions, and `ZoneStats`.

mod allocator_state;
mod flags;
mod frame;
mod frame_convert;
mod zone_stats;

pub use allocator_state::AllocatorState;
pub use flags::AllocFlags;
pub use frame::{Frame, PhysFrame};
pub use zone_stats::ZoneStats;
