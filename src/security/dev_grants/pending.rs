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

//! The one grant waiting for the person at the console. One at a time, as an
//! enrolment is (dev_roots/pending_rule.rs): a queue invites a flood and a
//! confirmation of the wrong one. Any answer clears it, so each request gets
//! one try. A live request is not replaced until it is two minutes old, so a
//! capsule cannot slip its own in while the person types the code they read.

use spin::Mutex;

#[derive(Clone, Copy)]
pub(super) struct Asked {
    pub(super) digest: [u8; 32],
    pub(super) ceiling: u64,
    pub(super) bit: u64,
}

/// How long a request holds the slot before another may take it.
const HOLD_MS: u64 = 120_000;

struct Slot {
    asked: Option<(Asked, u32, u64)>,
}

static SLOT: Mutex<Slot> = Mutex::new(Slot { asked: None });

/// Wait for `code` to be typed back for `asked`; false while another
/// request younger than two minutes holds the slot.
pub(super) fn arm(asked: Asked, code: u32, now_ms: u64) -> bool {
    let mut slot = SLOT.lock();
    if let Some((_, _, at)) = slot.asked {
        if now_ms.saturating_sub(at) < HOLD_MS {
            return false;
        }
    }
    slot.asked = Some((asked, code, now_ms));
    true
}

/// The request `answer` confirms, cleared whatever the answer.
pub(super) fn redeem(answer: u32) -> Option<Asked> {
    let (asked, code, _) = SLOT.lock().asked.take()?;
    (code == answer).then_some(asked)
}
