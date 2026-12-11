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
//! A wrong answer makes the next request wait, and a boot holds a bounded
//! number of requests not confirmed (security/consent_throttle.rs), so a
//! capsule cannot loop request and answer through the million codes.

use spin::Mutex;

use super::consent_throttle::{Refused, Throttle};

#[derive(Clone, Copy)]
pub(super) struct Asked {
    pub(super) digest: [u8; 32],
    pub(super) ceiling: u64,
    pub(super) bit: u64,
}

/// Why a request was not armed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Held {
    /// Another request, younger than two minutes, waits for the person.
    Busy,
    /// A wrong answer was given; no request before the wait ends.
    Wait,
    /// The requests of this boot not confirmed are spent.
    Spent,
}

/// How long a request holds the slot before another may take it.
const HOLD_MS: u64 = 120_000;

struct Slot {
    asked: Option<(Asked, u32, u64)>,
    throttle: Throttle,
}

static SLOT: Mutex<Slot> = Mutex::new(Slot { asked: None, throttle: Throttle::new() });

/// Wait for `code` to be typed back for `asked`, unless another request
/// younger than two minutes holds the slot or the throttle refuses.
pub(super) fn arm(asked: Asked, code: u32, now_ms: u64) -> Result<(), Held> {
    let mut slot = SLOT.lock();
    if let Some((_, _, at)) = slot.asked {
        if now_ms.saturating_sub(at) < HOLD_MS {
            return Err(Held::Busy);
        }
    }
    slot.throttle.admit(now_ms).map_err(|r| match r {
        Refused::Wait { .. } => Held::Wait,
        Refused::Spent => Held::Spent,
    })?;
    slot.asked = Some((asked, code, now_ms));
    Ok(())
}

/// The request `answer` confirms, cleared whatever the answer. A wrong
/// answer at `now_ms` makes the next request wait.
pub(super) fn redeem(answer: u32, now_ms: u64) -> Option<Asked> {
    let mut slot = SLOT.lock();
    let (asked, code, _) = slot.asked.take()?;
    if code == answer {
        slot.throttle.approved();
        Some(asked)
    } else {
        slot.throttle.failed(now_ms);
        None
    }
}
