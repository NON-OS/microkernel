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

//! The entropy capsule: a userland entropy pool service; declares its
//! client, embedded image, fast path, protocol, spawn and liveness state.

pub mod client;
mod embed;
pub mod fast;
mod protocol;
mod spawn;
mod state;

pub use spawn::{spawn_entropy_capsule, SpawnError};
pub use state::shared_state;
