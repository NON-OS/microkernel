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

//! The agent feed in NEVL v1 (abi/event_log_agents.md, .toml): what the
//! agent loop writes as it works and the city reads live. `Feed` is a
//! record; `body` writes it, `read_feed` reads it back and refuses a body
//! that is short, long, or holds a value outside the set of its field.

#![no_std]

extern crate alloc;

mod body;
mod feed;
mod feed_body;
mod feed_read;
mod feed_rest;
mod reader;

pub use body::{Body, MAX_TEXT};
pub use feed::Feed;
pub use feed_read::read_feed;
