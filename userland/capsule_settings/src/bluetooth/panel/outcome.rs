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
//! How a pairing from this page came out, beyond a failure the service
//! names: a device it paired, and a question left unanswered too long. A
//! number to compare, digits to type, or a wait on the device that goes
//! 30 s without an answer will not finish, so the page says so and how to
//! try again; closing the window stays the service's.

use nonos_bt_proto::{Asked, Link};

use super::known::Panel;
use super::reach::Reach;

/// How long pairing may wait on an answer before the page says to try
/// again: the Security Manager's own timeout (Vol 3, Part H, 3.4).
pub const ASK_STUCK_MS: i64 = 30_000;

/// The Last pairing row once a device paired in this page's window.
pub const PAIRED: &str = "Paired";
/// The Pairing row once the window that paired a device has shut.
pub const PAIRED_ANOTHER: &str = "Paired; P pairs another";
/// The Asks row once a question has waited too long.
pub const STUCK: &str = "No answer in 30 s; P to try again";
/// Under the Last pairing row while it says a pairing failed.
pub const TRY_AGAIN: &str = "P opens the window to try again";

/// Pairing waits on someone: a question asked of the user, or the device.
fn busy(p: &Panel) -> bool {
    p.reach == Reach::Answered && (p.asked != Asked::None || p.has(Link::WAITING))
}

/// After each look: when the wait began, kept until it ends.
pub fn mark_asked(p: &mut Panel, now_ms: i64) {
    if !busy(p) {
        p.asked_from_ms = None;
        p.said_stuck = false;
        return;
    }
    p.asked_from_ms.get_or_insert(now_ms);
}

/// The wait has gone past `ASK_STUCK_MS` with no answer.
pub fn stuck(p: &Panel, now_ms: i64) -> bool {
    busy(p) && p.asked_from_ms.is_some_and(|t| now_ms.saturating_sub(t) >= ASK_STUCK_MS)
}

/// A device paired, or a wait gone too long, said once on serial as
/// `[SETTINGS] Bluetooth: pairing: <words>`.
pub fn outcome_news(p: &mut Panel, now_ms: i64) -> Option<&'static str> {
    if p.paired && !p.said_paired {
        p.said_paired = true;
        return Some(PAIRED_SAID);
    }
    if stuck(p, now_ms) && !p.said_stuck {
        p.said_stuck = true;
        return Some(STUCK_SAID);
    }
    None
}

/// Said on serial when this page's window paired a device.
pub const PAIRED_SAID: &str = "paired";
/// Said on serial when a question has waited too long.
pub const STUCK_SAID: &str = "no answer in 30 seconds; P to try again";
