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

//! What the capsule remembers between requests: when reboot and shutdown
//! were last asked for, and capsule_acpi's last answer to the preparation.

pub struct PowerState {
    pub last_reboot_request_unix: u64,
    pub last_shutdown_request_unix: u64,
    /// What capsule_acpi answered to the last PREPARE_SLEEP, 0 for ready.
    pub last_acpi_prepare: i32,
}

impl PowerState {
    pub const fn new() -> Self {
        Self { last_reboot_request_unix: 0, last_shutdown_request_unix: 0, last_acpi_prepare: 0 }
    }
}
