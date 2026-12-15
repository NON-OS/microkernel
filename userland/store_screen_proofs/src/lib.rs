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

//! The Agora window mounted whole from capsule_app_store, with the modules
//! its main.rs mounts at the crate root, where its files name them.

extern crate alloc;

#[path = "../../capsule_app_store/src/store/mod.rs"]
pub mod store;

#[path = "../../capsule_model_fetch/src/need.rs"]
mod need;
#[path = "../../capsule_model_fetch/src/path.rs"]
mod path;
#[path = "../../capsule_model_fetch/src/size.rs"]
mod size;
#[path = "../../capsule_model_fetch/src/status_read.rs"]
mod status_read;
#[path = "../../capsule_model_fetch/src/status_wire.rs"]
mod status_wire;

mod net {
    pub use nonos_route_link::Route;
}
