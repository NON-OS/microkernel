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

//! Where a join from this page stands, in the steps a person can follow:
//! connecting (the driver associates and checks the password, in one call
//! it answers only when both are done), then getting an address (net_core's
//! DHCP), then connected. A step that waits too long says so with what to
//! do: the driver past its own 30 s budget with no answer, or no address 30 s
//! after the join, or at once when DHCP says it got none.

use crate::wifi::NetStatus;

/// How long a step may wait before the page says it is stuck.
pub const STUCK_MS: i64 = 30_000;
/// Past the driver's own 30 s join budget before its silence counts: the
/// answer has this long to come back once the budget ends the join.
pub const ANSWER_GRACE_MS: i64 = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinStep {
    /// The driver has the join: associating and checking the passphrase.
    Connecting,
    /// The driver has said nothing past its own budget.
    NoAnswer,
    /// Joined; net_core is asking the network for an address.
    Address,
    /// Joined, and no address came.
    NoAddress,
    /// Joined, with an address.
    Connected,
}

/// The step of a join handed to the driver at `out_ms`, if it is still out,
/// or joined at `joined_ms`, with net_core's lease `net`, at `now_ms`.
pub fn join_step(
    out_ms: Option<i64>,
    joined_ms: Option<i64>,
    net: &NetStatus,
    now_ms: i64,
) -> Option<JoinStep> {
    if let Some(at) = out_ms {
        let silent = now_ms.saturating_sub(at) >= STUCK_MS + ANSWER_GRACE_MS;
        return Some(if silent { JoinStep::NoAnswer } else { JoinStep::Connecting });
    }
    let at = joined_ms?;
    Some(match net {
        NetStatus::Bound { .. } => JoinStep::Connected,
        NetStatus::NoLease { .. } => JoinStep::NoAddress,
        _ if now_ms.saturating_sub(at) >= STUCK_MS => JoinStep::NoAddress,
        _ => JoinStep::Address,
    })
}

/// The Last join row's value for a step.
pub fn step_value(step: JoinStep) -> &'static str {
    match step {
        JoinStep::Connecting => CONNECTING,
        JoinStep::NoAnswer => NO_ANSWER,
        JoinStep::Address => ADDRESS,
        JoinStep::NoAddress => NO_ADDRESS,
        JoinStep::Connected => CONNECTED,
    }
}

/// What is said under the row for a step: what happens now, or what to do.
pub fn step_note(step: JoinStep) -> Option<&'static str> {
    match step {
        JoinStep::Connecting => Some(CONNECTING_NOTE),
        JoinStep::NoAnswer => Some(NO_ANSWER_NOTE),
        JoinStep::Address => Some(ADDRESS_NOTE),
        JoinStep::NoAddress => Some(NO_ADDRESS_NOTE),
        JoinStep::Connected => None,
    }
}

/// Whether the step waits too long and the row warns.
pub fn stuck(step: JoinStep) -> bool {
    matches!(step, JoinStep::NoAnswer | JoinStep::NoAddress)
}

pub const CONNECTING: &str = "Connecting";
pub const CONNECTING_NOTE: &str = "Joining the network and checking the passphrase";
pub const NO_ANSWER: &str = "No answer";
pub const NO_ANSWER_NOTE: &str = "None in 30 seconds; turn Wi-Fi off and on, then retry";
pub const ADDRESS: &str = "Getting an address";
pub const ADDRESS_NOTE: &str = "Joined; asking the network for an address";
pub const NO_ADDRESS: &str = "No address";
pub const NO_ADDRESS_NOTE: &str =
    "None in 30 seconds; C on the network tries again, or restart the router";
pub const CONNECTED: &str = "Connected";
