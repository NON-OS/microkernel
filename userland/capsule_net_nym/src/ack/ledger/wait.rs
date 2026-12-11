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

//! How long a fragment is given before it is sent again.

use super::limits::MAX_WAIT_MS;

/// The wait the reference client gives a fragment before resending it.
///
/// The mixing delay of the packet out, the delay home of the acknowledgement, half
/// as much again for the variance, and a fixed allowance for the gateways
/// either end. The floor is this capsule: it reads the link on an idle
/// tick, so an acknowledgement can sit unread for most of a second.
pub fn first_wait_ms(forward_delay_ms: u64, ack_delay_ms: u64) -> i64 {
    const ADDITION_MS: i64 = 1_500;
    const FLOOR_MS: i64 = 3_000;
    let delay = forward_delay_ms.saturating_add(ack_delay_ms).min(i64::MAX as u64 / 2) as i64;
    (delay + delay / 2 + ADDITION_MS).clamp(FLOOR_MS, MAX_WAIT_MS)
}

/// The wait after a resend: twice the last one, up to the cap.
///
/// A fragment lost once is likely to meet the same trouble again soon after,
/// a mix restarting or a gateway shedding load, and resending into it at the
/// same pace only adds to the load.
pub fn next_wait_ms(last_ms: i64) -> i64 {
    last_ms.saturating_mul(2).clamp(0, MAX_WAIT_MS)
}
