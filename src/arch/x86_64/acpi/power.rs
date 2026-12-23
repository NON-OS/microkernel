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

//! The kernel's ACPI power surface: shutdown, reboot, sleep and the
//! platform profile queries, gathered from the modules that do each.

pub use super::power_prepared::{prepare_shutdown, shutdown_prepared, PreparedOff};
pub use super::power_query::{is_mobile, is_server};
pub use super::power_reboot::{reboot, reboot_from};
pub use super::power_sleep::shutdown;
pub use super::power_types::{pm1_bits, SleepState};
