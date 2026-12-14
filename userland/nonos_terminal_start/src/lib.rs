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
//! The Marketplace window asks the Terminal to start an app built and
//! installed on this machine, by name alone (wire.rs); the Terminal checks
//! the name is one nonos dev may hold (name.rs) before it looks for it.
//! An app published on another machine is checked by the Terminal, its
//! root enrolled by the store and then started (release.rs, record.rs).

#![no_std]

extern crate alloc;

mod name;
mod record;
mod release;
mod wire;

pub use name::{valid, NAME_MAX};
pub use record::{record, release_number, RECORD_LEN, TRAILER_LEN};
pub use release::{
    enrol, parse_reply, parse_start_release, refused, start_release, Enrol, Reply, OP_ENROL,
    OP_REFUSED, OP_START_RELEASE, SENTENCE_MAX,
};
pub use wire::{answer, parse_answer, parse_request, request, Status, OP_START, OP_STARTED};
