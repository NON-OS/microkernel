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

//! Keyring request encoders: the header, the count request, the per-key
//! requests and the store request, re-exported for the client.

mod count;
mod header;
mod id_ops;
mod store;

pub(crate) use count::encode_count;
pub(crate) use id_ops::{
    encode_delete, encode_lock, encode_metadata, encode_retrieve, encode_unlock,
};
pub(crate) use store::encode_store;
