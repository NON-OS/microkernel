// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The floor read and raised over any transport (TCG2, a scripted TPM, swtpm).
//!
//! The floor is how far the counter has risen since its base. A TPM starts a
//! new counter above the highest value any counter on it ever held, and
//! TPM2_Clear does not reset that, so the value of a counter says nothing of
//! the releases of this machine. The base is the value of the counter when the floor
//! began, written once to its own index and locked there.
//!
//! Both live in the protected pair (pair.rs, NKA-2026-006): defined under the
//! owner hierarchy, written only under a policy the release approved for this
//! loader PCR 4, and used only when NV_ReadPublic shows the loader
//! definition. When the protected base is first written, the floor of the old
//! pair (0x01000020, 0x01000021) is carried across: the new base is the new
//! counter less the old floor. Deletion is closed by the owner and lockout
//! authorisations once they are set. Before then a deleted base is refused,
//! not defined again (pair_read.rs); a TPM clear deletes both indices, and the
//! floor shadow on the data volume restores the floor (anti_rollback).

use super::authorize::{authorized, Policy};
use super::floor_cmd::{floor_read, succeeded, FloorRead};
use super::name_check::{found, Found};
use super::old_pair::old_floor;
use super::pair::{define, Pair, BOOT};
use super::pair_read::{pair_read_with, PairRead};
use super::pair_cmd::{increment as nv_increment, read as nv_read, write, write_lock};
use super::policy_digest::{TPM_CC_NV_INCREMENT, TPM_CC_NV_WRITE, TPM_CC_NV_WRITE_LOCK};
use super::submit::send;

pub use super::submit::Submit;

/// The most increments one boot makes.
const MAX_RAISE: u32 = 4096;

fn read(submit: &mut impl Submit, index: u32) -> FloorRead {
    match send(submit, &nv_read(index)) {
        Some((r, n)) => floor_read(&r, n),
        None => FloorRead::Unreadable,
    }
}

pub(super) fn ran(submit: &mut impl Submit, cmd: &[u8]) -> bool {
    send(submit, cmd).is_some_and(|(r, n)| succeeded(&r, n))
}

/// One increment of `counter`, under the approved policy.
fn increment(submit: &mut impl Submit, policy: &Policy, counter: u32) -> bool {
    match authorized(submit, policy, TPM_CC_NV_INCREMENT) {
        Some(session) => ran(submit, &nv_increment(counter, session)),
        None => false,
    }
}

/// `index` ready for use, and whether it was written: the loader
/// definition, defined now if absent. What was found instead for a squatted
/// index or a define the TPM refused, for instance when another system holds
/// the owner authorisation.
pub(super) fn ours(submit: &mut impl Submit, index: u32, public: &[u8]) -> Result<bool, Found> {
    match found(submit, index, public) {
        Found::Ours { written } => Ok(written),
        Found::Absent if ran(submit, &define(public)) => Ok(false),
        other => Err(other),
    }
}

/// The value of the counter. One never incremented is incremented once, which
/// needs the approved policy; pair_read.rs defines the base before this.
pub(super) fn counter_value(submit: &mut impl Submit, policy: &Policy, p: Pair) -> Option<u64> {
    match read(submit, p.counter) {
        FloorRead::Value(v) => Some(v),
        FloorRead::Uninitialized if increment(submit, policy, p.counter) => match read(submit, p.counter) {
            FloorRead::Value(v) => Some(v),
            _ => None,
        },
        _ => None,
    }
}

/// The base, and whether it was set now. A base not yet written is set to
/// the counter less the floor of the old pair (the boot pair alone), the counter first raised to that
/// floor when it is below it, then written and locked under the policy.
pub(super) fn base(submit: &mut impl Submit, policy: &Policy, written: bool, value: u64, p: Pair) -> Option<(u64, u64, bool)> {
    if written {
        return match read(submit, p.base) {
            FloorRead::Value(b) if b <= value => Some((value, b, false)),
            _ => None,
        };
    }
    let carried = if p.carries_old { old_floor(submit).unwrap_or(0) } else { 0 };
    let mut value = value;
    let mut steps = 0u32;
    while value < carried {
        if steps >= MAX_RAISE || !increment(submit, policy, p.counter) {
            return None;
        }
        value += 1;
        steps += 1;
    }
    let b = value - carried;
    let session = authorized(submit, policy, TPM_CC_NV_WRITE)?;
    if !ran(submit, &write(p.base, b, session)) {
        return None;
    }
    /* A base left unlocked still holds the floor: only the policy writes it. */
    if let Some(session) = authorized(submit, policy, TPM_CC_NV_WRITE_LOCK) {
        let _ = ran(submit, &write_lock(p.base, session));
    }
    Some((value, b, true))
}

/// The floor, and whether its base was set on this read (a new TPM, a TPM
/// cleared, or the first boot after the old pair). `None` for a deleted base
/// as for any unreadable pair; pair_read.rs tells the two apart.
pub fn floor_and_base_with(submit: impl Submit, policy: &Policy) -> Option<(u64, bool)> {
    match pair_read_with(submit, policy, BOOT) {
        PairRead::Floor { floor, set } => Some((floor, set)),
        PairRead::NotStarted
        | PairRead::Taken
        | PairRead::Broken
        | PairRead::Silent
        | PairRead::BaseDeleted => None,
    }
}

/// The floor.
pub fn floor_with(submit: impl Submit, policy: &Policy) -> Option<u64> {
    floor_and_base_with(submit, policy).map(|(floor, _)| floor)
}

/// Raise the floor to `target`, one increment a step, each under the
/// approved policy; true once it is at or above it.
pub fn raise_with(mut submit: impl Submit, policy: &Policy, target: u64) -> bool {
    let Some(mut current) = floor_with(&mut submit, policy) else {
        return false;
    };
    let mut steps = 0u32;
    while current < target {
        if steps >= MAX_RAISE || !increment(&mut submit, policy, BOOT.counter) {
            return false;
        }
        current += 1;
        steps += 1;
    }
    true
}
