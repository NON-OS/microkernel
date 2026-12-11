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

//! capsule_driver_virtio_blk ops, header, endpoint and errnos.

#[path = "../../../capsule_driver_virtio_blk/src/protocol/endpoint.rs"]
pub mod endpoint;
#[path = "../../../capsule_driver_virtio_blk/src/protocol/errno.rs"]
pub mod errno;
#[path = "../../../capsule_driver_virtio_blk/src/protocol/header.rs"]
pub mod header;
#[path = "../../../capsule_driver_virtio_blk/src/protocol/instance.rs"]
pub mod instance;
#[path = "../../../capsule_driver_virtio_blk/src/protocol/ops.rs"]
pub mod ops;
