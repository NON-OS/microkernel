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

//! Where starting the core is (start.rs), and what one tick of it does.

use alloc::string::String;

pub const LOOK_MS: i64 = 20_000;
pub const EVERY_MS: i64 = 250;
/// Starts of the core, under one name or after one loss, that may end
/// without listening before the window stops on it.
pub const MAX_STARTS: u8 = 3;
/// How long a core's run may go on without listening, from the launch that
/// started it: a first start migrates two new databases, which takes
/// minutes on an emulated machine.
pub const WAIT_MS: i64 = 600_000;
/// Why the window stopped on a core that ran and never listened.
pub const DID_NOT_START: &str = "the core did not start";
/// MkAppLaunch's busy answer: a run is going.
pub const EBUSY: i64 = -16;
/// The launch answer while setup's choice refuses software installed here:
/// init queued nothing, and asking again installs nothing until it changes.
pub const EACCES: i64 = -13;
/// How often a launch is asked again while setup refuses: an answer the
/// kernel gives at once, with no install behind it.
pub const SETUP_EVERY_MS: i64 = 5_000;
/// The longest wait between two looks for the core's endpoint.
pub const LOOK_MAX_MS: i64 = 4_000;

/// The wait before look `n` after a launch: EVERY_MS, twice as long each
/// time, up to LOOK_MAX_MS.
pub fn look_gap(n: u8) -> i64 {
    EVERY_MS.saturating_mul(1 << n.min(8)).min(LOOK_MAX_MS)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// A launch to ask, with this word if any.
    Launch(Option<String>),
    /// Launched at `since`, `named` with the person's name or not.
    Look { since: i64, named: bool },
    /// The core ended without listening and had no name: its name is asked for.
    Ask,
    /// The endpoint answered.
    Up,
    /// Nothing more to try, and why.
    Stopped(&'static str),
}

/// What a tick does: the launch to ask, then whether to look.
pub struct Step {
    pub launch: Option<Option<String>>,
    pub look: bool,
}
