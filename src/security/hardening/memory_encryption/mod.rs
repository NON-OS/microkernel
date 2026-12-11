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

//! Memory region encryption: the engine, the region registry and the
//! encrypt and decrypt API, re-exporting their items and types.

mod api;
mod engine;
pub mod region;
mod types;

pub use api::{
    decrypt_region, encrypt_region, protect_sensitive, rotate_keys, unprotect_sensitive,
};
pub use engine::{init, is_initialized};
pub use region::{
    get_protected_regions, get_region, is_region_protected, register_region, unregister_region,
    update_region,
};
pub use types::{EncryptedRegion, EncryptionError, MemEncryptStats};
