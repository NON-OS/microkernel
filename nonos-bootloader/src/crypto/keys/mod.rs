// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

mod init;
mod query;
mod state;
mod store;
mod store_add;
mod types;
mod util;

pub use init::{init_nonos_keys, init_production_keys, is_initialized};
pub use query::{
    get_build_timestamp, get_key_fingerprint, get_nonos_key, get_nonos_key_id, key_count,
};
pub use state::{KERNEL_KEY_IS_RELEASE, KEYSTORE, NONOS_MLDSA65_PUBLIC_KEY, NONOS_SIGNING_KEY};
pub use store::KeyStore;
pub use types::{KeyId, MAX_KEYS, PK_LEN};
pub use util::{constant_time_eq, derive_keyid};
