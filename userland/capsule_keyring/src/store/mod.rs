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

mod count;
mod delete;
mod ended;
mod eth_secret;
mod eth_valid;
mod generation;
mod insert;
mod list;
mod lock;
mod made;
mod metadata;
mod named;
mod offered;
mod retrieve;
mod shield_seed;
mod state;
mod store_key;
mod types;
mod unlock;
mod wipe;

pub use eth_valid::eth_secret_valid;
pub use shield_seed::{Words, MAX_WORDS as SHIELD_MAX_WORDS};
pub use types::{KeyMetadata, KeyType, Store, StoreError, MAX_KEYS, MAX_KEYS_PER_OWNER};
