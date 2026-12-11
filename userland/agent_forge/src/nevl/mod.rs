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

//! The events of the run in NEVL v1 (abi/event_log.md), the log the city draws,
//! the flight recorder replays and the jury checks: written beside the NTGE
//! log, record by record, as the events of the forge happen.

mod built;
mod mirror;
mod reopen;
mod scan;
mod tested;
mod writer;

pub use built::{built, BUILD_DONE, RUN_TASK};
pub use mirror::{mirror, Mirror};
pub use nonos_agentfeed::{read_feed, Body, Feed, MAX_TEXT};
pub use scan::{approved_ms, wall_ms_of};
pub use writer::{Nevl, SEAL_EVERY};
