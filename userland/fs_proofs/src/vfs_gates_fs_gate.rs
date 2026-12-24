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

//! The fs_gate of the capsule as gates.rs names it: refuse.rs, root_ask.rs
//! and rule.rs as they ship, beside the siblings they read.

pub(crate) use super::super::caller_root;
pub(crate) use crate::normalize;
pub(crate) use crate::protocol::Request;
pub(crate) use crate::server::{owned, reach, read_only, tool_tree};
#[path = "../../capsule_vfs/src/server/fs_gate/refuse.rs"]
mod refuse;
#[path = "../../capsule_vfs/src/server/fs_gate/root_ask.rs"]
pub(crate) mod root_ask;
#[path = "../../capsule_vfs/src/server/fs_gate/rule.rs"]
mod rule;
pub(crate) use caller_root::Met;
pub(crate) use refuse::{owned_refusal, read_only_refusal, refusal, tool_refusal};
pub(crate) use refuse::{Asks, CAP_FILE_SYSTEM};
