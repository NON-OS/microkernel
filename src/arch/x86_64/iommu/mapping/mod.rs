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

//! IOMMU domain mappings: identity and range map, range unmap, range
//! checks and the flush that follows a change.

mod commit;
mod domain_root;
mod flush_rule;
mod leaves;
mod map_identity;
mod map_range;
mod unmap_range;
mod validate_range;

pub use map_identity::map_identity;
pub use map_range::map_range;
pub use unmap_range::unmap_range;
