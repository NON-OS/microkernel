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

//! Choosing the three relays a circuit runs over.

mod build;
pub mod draw;
mod exits;
pub mod guard_pick;
mod ports;
mod refused;
mod relay;
mod select;
mod short;
mod through;
mod weights;

pub use build::{draw_middle, draw_path, draw_path_through};
pub use exits::Exits;
pub use ports::Ports;
pub use relay::{Family, Flags, Relay, FAMILY_MAX};
pub use select::{any_exit, Taken};
pub use short::short_of;
pub use weights::Weights;
