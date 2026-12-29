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

//! A request answered after its caller stopped waiting: said on one line,
//! with its op and the milliseconds it took, so a log tells an answer that
//! came too late from one that never came. The callers of this server wait
//! `CALLER_WAIT_MS` for an answer (capsule_driver_usb_msc xhci/call.rs).
//! Pure, so the proofs read it.

use alloc::format;
use alloc::string::String;

/// How long a caller waits for an answer.
pub const CALLER_WAIT_MS: u64 = 12_000;

/// The line for a request of `op` answered `took_ms` after it came, None
/// while its caller still waited.
pub fn late(op: u16, took_ms: u64) -> Option<String> {
    (took_ms > CALLER_WAIT_MS).then(|| {
        format!(
            "[driver_xhci] op {op:#06x} answered {took_ms} ms after it came, past the {} ms its \
             caller waits\n",
            CALLER_WAIT_MS
        )
    })
}
