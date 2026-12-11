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

//! The layout types: `LayoutConfig`, `ModuleRegion`, `PercpuRegion`,
//! `Region`, `RegionKind`, `Section` and `StackRegion`.

mod config;
mod module;
mod percpu;
mod region;
mod region_kind;
mod section;
mod stack;

pub use config::LayoutConfig;
pub use module::ModuleRegion;
pub use percpu::PercpuRegion;
pub use region::Region;
pub use region_kind::RegionKind;
pub use section::Section;
pub use stack::StackRegion;
