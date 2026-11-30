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

//! Reporting how far the transport has got.

use crate::manager::{availability, Availability, Bootstrap, Manager};
use crate::protocol::HDR_LEN;

/// Body: bootstrap stage, relay count, circuit count, open circuit count,
/// then availability (0 starting, 1 up, 2 unavailable) and its reason
/// (manager/availability_rule.rs, Why; 0 unless unavailable). While Tor is
/// unavailable the stage byte is 4, past ready, so a reader that knows only
/// stages 0 to 3 shows an unknown stage and never a false "ready".
///
pub fn status(state: &Manager, now: u64, tx: &mut [u8]) -> u32 {
    let available = availability::of(state, now);
    let stage: u8 = match (available, state.bootstrap) {
        (Availability::Unavailable(_), _) => 4,
        (_, Bootstrap::Cold) => 0,
        (_, Bootstrap::Anchored) => 1,
        (_, Bootstrap::Joining) => 2,
        (_, Bootstrap::Ready) => 3,
    };
    let open =
        state.circuits.iter().filter(|c| c.stage == crate::circuit::CircuitStage::Open).count();
    let body = HDR_LEN;
    tx[body] = stage;
    tx[body + 1..body + 5].copy_from_slice(&(state.relays.len() as u32).to_le_bytes());
    tx[body + 5..body + 9].copy_from_slice(&(state.circuits.len() as u32).to_le_bytes());
    tx[body + 9..body + 13].copy_from_slice(&(open as u32).to_le_bytes());
    let (code, why) = wire(available);
    tx[body + 13] = code;
    tx[body + 14] = why;
    15
}

/// Availability as two wire bytes.
pub fn wire(a: Availability) -> (u8, u8) {
    match a {
        Availability::Starting => (0, 0),
        Availability::Up => (1, 0),
        Availability::Unavailable(why) => (2, why as u8),
    }
}
