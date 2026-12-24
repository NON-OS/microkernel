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

mod kept;
mod keys_file;
mod names;

pub use kept::{kept_status, keys_read, may_restore, KeysRead};
pub use keys_file::{decode_keys, encode_keys, KeysRefused, KEYS_FILE_MAX};
pub use names::{listing_ids, listing_path, DIR, KEYS_PATH, PREFIX};
