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

//! One pass: is a remembered network due, and if one is in range, join it.
//!
//! Nothing happens unless the policy store says this boot keeps state (it
//! does only once it restored what setup kept, and never in amnesic mode)
//! and the Wi-Fi switch is not off; then the saved list is opened (`saved`).
//! A network is in range when the scan heard its name; a hidden
//! one, whose beacons carry no name, is tried anyway (the driver probes for it
//! by name, the only case a saved name goes on the air). Each join carries the
//! saved flags, so a network saved as WPA3 is never joined with WPA2.

use nonos_wifi_client::{ScanNetwork, ScanOutcome};

use super::join::join;
use super::machine::{Step, CALL_MS};
use super::ready::ready;
use super::saved::saved;

/// `only`, during a rejoin, names the one network a pass may join.
pub fn attempt(tried: u8, only: Option<&[u8]>) -> Step {
    let driver = match ready() {
        Ok(driver) => driver,
        Err(step) => return step,
    };
    let saved = match saved() {
        Ok(saved) => saved,
        Err(step) => return step,
    };
    let Some(list) = saved.as_ref() else { return Step::NotYet };
    if list.is_empty() {
        return Step::Done;
    }
    let wanted = |i: usize| only.is_none_or(|s| list.ssid(i) == s);
    let mut due = (0..list.len()).filter(|&i| tried & (1 << i) == 0 && wanted(i)).peekable();
    if due.peek().is_none() {
        return Step::Done;
    }
    // The driver answers a scan from what its background scan heard; a driver
    // too busy to answer in CALL_MS is not ready for a join either.
    let mut heard = [ScanNetwork::EMPTY; 16];
    let (count, outcome, _) = driver.scan_within(&mut heard, CALL_MS);
    if outcome != ScanOutcome::Scanned {
        return Step::NotYet;
    }
    let in_range = |i: usize| {
        list.join_flags(i).hidden || heard[..count].iter().any(|n| n.ssid() == list.ssid(i))
    };
    let Some(i) = due.find(|&i| in_range(i)) else {
        return Step::NoneInRange;
    };
    super::wifi_state::set(super::wifi_state::JOINING);
    let step = join(&driver, list, i, only.is_some());
    /* A join still running in the driver stays joining; any other answer
     * is read again by the next look. */
    if let Step::Answered { joined, .. } = step {
        super::wifi_state::set(if joined {
            super::wifi_state::JOINED
        } else {
            super::wifi_state::SEARCHING
        });
    }
    step
}
