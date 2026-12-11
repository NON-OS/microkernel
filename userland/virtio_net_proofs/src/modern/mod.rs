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

//! Mounts the modern config of the virtio-net driver, queue programming and spec.

// The modern transport read of struct virtio_net_config, and the queues it
// asks the device for and programs, as they ship.
#[path = "../../../capsule_driver_virtio_net/src/setup/modern/config.rs"]
pub mod config;
#[path = "../../../capsule_driver_virtio_net/src/setup/modern/program.rs"]
pub mod program;
#[path = "../../../capsule_driver_virtio_net/src/setup/modern/spec.rs"]
pub mod spec;
