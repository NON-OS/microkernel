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

//! The Settings window mounted from capsule_settings, its modules public so
//! the goldens can build the state each screen is painted from.

extern crate alloc;

mod defaults;

#[path = "../../capsule_settings/src/bluetooth/mod.rs"]
pub mod bluetooth;
#[path = "settings_mount/settings.rs"]
pub mod settings;
#[path = "../../capsule_settings/src/wifi/mod.rs"]
pub mod wifi;
