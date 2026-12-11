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

//! Named constants for the 4 KiB, 16 KiB and 64 KiB translation granules.

use super::kind::Granule;

pub const GRANULE_4K: Granule = Granule::G4K;
pub const GRANULE_16K: Granule = Granule::G16K;
pub const GRANULE_64K: Granule = Granule::G64K;
