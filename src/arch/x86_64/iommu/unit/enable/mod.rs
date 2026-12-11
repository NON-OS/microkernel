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

//! VT-d unit enabling: firmware release, invalidation queue start, root
//! table install, translation enable and the combined `bring_into_service`.

mod firmware_remap;
mod invalidation;
mod release;
mod root_table;
mod service;
mod translation;

pub use release::{release_from_firmware, release_protected_regions, Released};
pub use root_table::install_root_table;
pub use service::bring_into_service;
pub use translation::enable_translation;
