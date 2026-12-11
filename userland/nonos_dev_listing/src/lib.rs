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
//! The Agora listing of an app built with `nonos dev`: its entry and
//! release (fields.rs), and the proposal the Terminal hands the key holder,
//! checked and sealed into the one-entry index the market reads (seal.rs).

#![no_std]

extern crate alloc;

mod fields;
mod seal;

pub use fields::{capabilities, entry, free, release, Built, APP_PREFIX, ARCH};
pub use seal::{key_id, proposal, seal, summary, Refusal, OPERATOR_ID, PROPOSAL_MAX};
