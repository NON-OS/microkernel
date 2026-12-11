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

//! How an ask ends: settled by its answer, voided, or lapsed, and the wait
//! each void starts.

use core::sync::atomic::Ordering::SeqCst;

use super::record::record;
use super::screen::blank;
use super::state::{now_ms, Asks, Verdict, ASKING};
use crate::security::workbench::rule::answer;

/// The answer is in: keys no longer belong to the kernel, except the ones
/// still held, and the strip is blanked. The ask stays, with its verdict,
/// until the asker collects it or it lapses.
pub(super) fn settle(asks: &mut Asks) {
    ASKING.store(false, SeqCst);
    blank(asks);
}

pub(super) fn missed(asks: &mut Asks) {
    asks.misses = asks.misses.saturating_add(1);
    asks.not_before_ms = now_ms().saturating_add(answer::wait_ms(asks.misses));
}

/// The ask voided: gone, the strip blanked if it was shown, and the wait
/// started unless a decline already started it.
pub(super) fn void(asks: &mut Asks) {
    let why = match asks.pending.as_ref().map(|p| p.verdict) {
        Some(Verdict::Approved { .. }) => "approved, not collected in time",
        Some(Verdict::Declined) => "declined",
        _ => "unanswered",
    };
    void_as(asks, why);
}

/// `void`, recording the end of a publish ask as `why`.
pub(super) fn void_as(asks: &mut Asks, why: &str) {
    let verdict = asks.pending.as_ref().map(|p| p.verdict);
    if let Some(p) = asks.pending.take() {
        record(&p, why);
    }
    ASKING.store(false, SeqCst);
    match verdict {
        Some(Verdict::Asking) => {
            missed(asks);
            blank(asks);
        }
        Some(Verdict::Approved { .. }) => missed(asks),
        Some(Verdict::Declined) | None => {}
    }
}

/// An ask unanswered past its minute, or an approval not applied in time,
/// is void. A decline stays until the asker collects it, or the minute is
/// out.
pub(super) fn expire(asks: &mut Asks) {
    let now = now_ms();
    let over = match asks.pending.as_ref() {
        Some(p) => match p.verdict {
            Verdict::Approved { until_ms } => answer::lapsed(now, until_ms),
            _ => answer::lapsed(now, p.until_ms),
        },
        None => false,
    };
    if over {
        void(asks);
    }
}
