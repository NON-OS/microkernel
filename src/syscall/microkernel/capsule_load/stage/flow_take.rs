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

//! Step 4 of a staged call (ADR 0004, checks page): an entry of the books for
//! the class and the account, or ENOMEM. The promise of the frames is made at
//! the claim of step 8, with no yield between it and the start of the claim
//! (`flow_call.rs`), so an entry that waits at the gate promises nothing.

use alloc::sync::Arc;

use super::super::stage_bounds::{Class, Pages};
use super::account::{StageAccount, Token};
use super::books::NoRoom;
use super::entry::{Ticket, Worker};
use super::flow::{step, Step, RUN_STEPS};
use super::hands::{Hands, Note};
use super::work::Pick;
use crate::syscall::microkernel::errnos::{ERRNO_NOMEM, ERRNO_PERM};

/// Where a take finds the account it charges: asked at each admit and dropped
/// with its hold, so no reference to the account lives across a pause, where
/// a thread killed parks for good.
pub(crate) trait AccountOf {
    /// The name of the account, which the reclaim between the admits keys on.
    fn token(&self) -> Token;
    /// The account itself, or none once it is gone.
    fn account(&self) -> Option<Arc<StageAccount>>;
}

impl AccountOf for Arc<StageAccount> {
    fn token(&self) -> Token {
        StageAccount::token(self)
    }

    fn account(&self) -> Option<Arc<StageAccount>> {
        Some(Arc::clone(self))
    }
}

/// An entry for a call of `pid` of `class` staging `pages` frames, charged to
/// the account of `of`. A `Live` entry of `pid` is stale and made `Dying`
/// first. With no room, the call zeroes and frees the dying runs of its
/// account, at most as many as the account may hold, then asks once more.
/// EPERM once the account is gone.
pub(crate) fn take<H: Hands, A: AccountOf>(
    h: &mut H,
    pid: u32,
    of: &A,
    call: (Class, Pages),
) -> Result<Ticket, i64> {
    if let Some(given) = h.hold(|b| b.make_dying(pid)) {
        drop(given);
        h.line(&Note::Stale { pid });
    }
    if let Ok(t) = admit(h, pid, of, call)? {
        return Ok(t);
    }
    let own = Pick::DyingOf(of.token());
    let (_, entries) = call.0.entries();
    for _ in 0..RUN_STEPS.saturating_mul(entries) {
        match step(h, Worker::Call(pid), own) {
            Step::Idle => break,
            Step::Worked => h.pause(),
            Step::Freed => {}
        }
    }
    admit(h, pid, of, call)?.map_err(|_| ERRNO_NOMEM)
}

/// One admit, with the account asked for it and dropped once its hold ends.
fn admit<H: Hands, A: AccountOf>(
    h: &mut H,
    pid: u32,
    of: &A,
    call: (Class, Pages),
) -> Result<Result<Ticket, NoRoom>, i64> {
    let account = of.account().ok_or(ERRNO_PERM)?;
    Ok(h.hold(|b| b.admit(pid, &account, call)))
}
