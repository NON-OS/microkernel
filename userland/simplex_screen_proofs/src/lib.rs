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

//! The SimpleX window's model, protocol and transports, and the modules its
//! paint is made of, mounted by `#[path]` under the names the capsule gives
//! them, so a test can build a model and paint it. The window's own event
//! loop, its pump and its calls to other programs are not mounted: they
//! have no server on the host.

extern crate alloc;

#[path = "../../capsule_simplex_ui/src/link/mod.rs"]
pub mod link;
#[path = "../../capsule_simplex_ui/src/model/mod.rs"]
pub mod model;
#[path = "../../capsule_simplex_ui/src/proto/mod.rs"]
pub mod proto;
#[path = "ui_mount.rs"]
pub mod ui;
