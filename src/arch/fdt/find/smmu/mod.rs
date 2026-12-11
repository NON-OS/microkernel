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

//! SMMUv3 discovery in the device tree: `find`, `SmmuInfo`, named SPIs and
//! the PCI `iommu-map` types and parser.

mod find;
mod info;
mod irqs;
mod map;
mod map_parse;

pub use find::find;
pub use info::SmmuInfo;
pub use map::{IommuMap, MapEntry, MAX_MAP_ENTRIES};
pub use map_parse::pci_iommu_map;
