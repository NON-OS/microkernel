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

//! The keyring capsule: a userland key store service; declares its caller
//! gate, client, embedded image, protocol, spawn and state, and re-exports
//! `store`, `retrieve` and the key types.

mod capability;
pub mod client;
mod embed;
mod error;
mod protocol;
mod spawn;
mod state;
mod types;

pub use client::{retrieve, store};
pub use error::KeyringCapsuleError;
pub use spawn::{spawn_keyring_capsule, SpawnError};
pub use state::shared_state;
pub use types::{KeyMetadata, KeyType};
