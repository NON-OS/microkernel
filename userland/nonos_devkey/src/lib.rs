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
//! The keyring developer key ops on the wire (wire.rs) and the requests a
//! Terminal sends and the replies it reads (client.rs).

#![no_std]

extern crate alloc;

pub mod client;
pub mod quote_client;
pub mod quote_wire;
pub mod wire;

pub use client::{
    answer, done_request, key, key_request, publish_request, withdraw_request, withdrawn, Answer,
};
pub use quote_client::{quote_hash, quote_request, quoted, quoted_request};
pub use quote_wire::{parse_quote, parse_quoted, Quote, RECEIPT_MAX, TRAILER_MAX};
pub use wire::{
    app_named, parse_done, parse_key, parse_publish, APP_MAX, EINPROGRESS, OPS, OP_DEV_KEY,
    OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE, OP_DEV_PUBLISH_WITHDRAW, OP_DEV_QUOTE, OP_DEV_QUOTED,
};
