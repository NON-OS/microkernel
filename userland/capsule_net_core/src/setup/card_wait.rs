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
//! When to say that no network card started. A device whose driver could
//! not bring it up (virtio_net on a machine with no IOMMU, a card no driver
//! takes) leaves no driver service to bind, and the stack waited silently:
//! the log said nothing, and a person was told to plug in a cable that was
//! already there. Said once, NO_CARD_SAY_MS after the first look with no
//! driver running, and never once one is.

pub const NO_CARD_SAY_MS: i64 = 60_000;

/// Whether any of `names` is a card that has started: its driver runs
/// (`port_of` finds its service) and answers with its MAC (`has_mac`). A
/// driver registers its service at spawn, before it has a device, and a USB
/// network driver runs from boot with none, answering no MAC until one is
/// plugged in: a running driver alone is no card.
pub fn any_started(
    names: impl Iterator<Item = &'static str>,
    port_of: impl Fn(&str) -> Option<u32>,
    has_mac: impl Fn(u32) -> bool,
) -> bool {
    names.filter_map(port_of).any(has_mac)
}

/// The lease-status state byte: no card NØNOS can start, no lease yet, a
/// link that has waited too long for one, bound. A reader that takes
/// `>= STATE_BOUND` as bound reads every other state as not bound.
pub const STATE_NO_CARD: u8 = 0;
pub const STATE_UNBOUND: u8 = 1;
pub const STATE_NO_LEASE: u8 = 2;
pub const STATE_BOUND: u8 = 3;

/// The state a lease status reports: `overdue` is a bound link that has gone
/// the lease wait without one.
pub fn lease_state(bound: bool, no_card: bool, overdue: bool) -> u8 {
    match (bound, no_card, overdue) {
        (true, _, _) => STATE_BOUND,
        (false, true, _) => STATE_NO_CARD,
        (false, false, true) => STATE_NO_LEASE,
        (false, false, false) => STATE_UNBOUND,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CardWait {
    since_ms: Option<i64>,
    said: bool,
}

impl CardWait {
    pub const fn new() -> Self {
        Self { since_ms: None, said: false }
    }

    /// Whether no driver has run for NO_CARD_SAY_MS up to the last look, so
    /// there is no card NØNOS can start; false again once one runs.
    pub fn no_card(&self, now_ms: i64) -> bool {
        self.since_ms.is_some_and(|since| now_ms - since >= NO_CARD_SAY_MS)
    }

    /// Whether to say it now: `driver` is whether any card has started
    /// (`any_started`).
    pub fn observe(&mut self, now_ms: i64, driver: bool) -> bool {
        if driver {
            self.since_ms = None;
            return false;
        }
        let since = *self.since_ms.get_or_insert(now_ms);
        if self.said || now_ms - since < NO_CARD_SAY_MS {
            return false;
        }
        self.said = true;
        true
    }
}
