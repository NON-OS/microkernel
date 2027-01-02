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

//! The agent loop that runs inside NONOS, for one goal: the person's goal
//! and a sealed test in, one file written in the run's folder, the sealed
//! test run in a box, and the run shipped or refused with its reason.
//!
//! The crate does no I/O. The model (engine.tide), the folder and the box
//! are the ports of `ports`, which the capsule fills; every step goes into
//! the run's event log (NEVL, abi/event_log.md) as it happens, so the City
//! can draw it while it runs. The agent holds nothing past those ports: no
//! network, no wallet, one folder, and the sealed test is never one of the
//! paths it may write.

#![no_std]

extern crate alloc;

pub mod diff;
pub mod lang;
pub mod log;
pub mod objection;
pub mod plan;
pub mod ports;
pub mod prompt;
pub mod py_names;
pub mod reply;
pub mod review;
pub mod run;
pub mod sealed;
pub mod show;
pub mod tide;
mod tide_wire;

/// How a call to engine.tide failed, in the words the run says.
pub use tide_wire::errno_line;
pub mod watch;

pub use lang::Lang;
pub use ports::{Answer, BoxEnd, Engine, Folder, TestBox, Verdict};
pub use run::{Ended, Objection, Run, Step};
pub use sealed::Sealed;
pub use show::{Role, Show, Unseen};
