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

//! Whether the last thermal word says a zone is hot, and critical.

use crate::hardware::broker::acpi::platform_event::{CRITICAL, HOT};

pub(super) fn zone_heat() -> Option<(bool, bool)> {
    let now = crate::sys::clock::since_boot_ms();
    let w = crate::hardware::broker::acpi::thermal_watch::latest(now)?;
    Some((w & HOT != 0, w & CRITICAL != 0))
}
