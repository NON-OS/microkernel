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
//! Talking to a remote repository over the git smart HTTP protocol.

mod clone;
mod discover;
mod fetch;
mod fetch_branch;
mod fetch_error;
mod fetch_reply;
mod pack_body;
mod pull;
mod push;
mod report;

pub use clone::clone;
pub use discover::discover;
pub use fetch::fetch;
pub use fetch_branch::{fetch_branch, Depth, Fetched};
pub use fetch_error::FetchError;
pub use fetch_reply::{read_fetch_reply, FetchReply};
pub use pull::pull_ff;
pub use push::push;
