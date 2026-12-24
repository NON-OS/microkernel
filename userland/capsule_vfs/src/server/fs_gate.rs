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

//! Who vfs answers.
//!
//! The store holds every file the person keeps and the packages the next
//! boot trusts. FileSystem is the bit the kernel grants for it, and vfs
//! served any process that found its port, so the bit decided nothing. vfs
//! now answers the kernel-internal client, which arrives as sender pid 0,
//! and otherwise only a sender the kernel says holds FileSystem. The kernel
//! is asked on every request: a cached verdict would outlive the holder
//! exit and follow its pid to whatever process is handed that pid next.

mod caller_root;
pub(super) mod guard;
mod live;
mod owned;
mod paths;
pub(super) use paths::named;
mod reach;
mod read_only;
mod refuse;
mod root_ask;
mod rooted;
mod rule;
pub(super) mod run_start;
mod scope;
mod tool_tree;

pub use refuse::CAP_FOREIGN_EXEC;
pub(super) use refuse::{owned_refusal, read_only_refusal, refusal, tool_refusal, Asks};
pub(super) use {caller_root::Met, live::Live, root_ask::request_root};

// The names root_ask.rs and refuse.rs read from here.
pub(super) use super::handlers::path::normalize;
pub(super) use crate::protocol::Request;
