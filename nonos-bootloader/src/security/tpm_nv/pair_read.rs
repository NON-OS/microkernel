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

//! The protected pair read whole, and a deleted base told apart from a new
//! TPM (NKA-2026-006).
//!
//! The base is defined before the counter is first incremented, so a counter
//! that has been written always has a base beside it. A written counter with
//! no base therefore means the base was deleted, which before the installer
//! seals the owner needs only the empty owner password. The loader used to
//! define it again from the counter, and the floor began again at 0; it now
//! refuses the boot. A TPM clear deletes both indices, so the pair starts
//! again as on a new TPM and the floor shadow of the data volume restores the
//! floor (floor_rule.rs): that clear is the way back.

use super::authorize::Policy;
use super::floor_seq::{base, counter_value, ours, ran, Submit};
use super::name_check::{found, Found};
use super::pair::{define, nv_public, Pair, BASE_ATTRIBUTES, COUNTER_ATTRIBUTES};
use super::policy_digest::auth_policy;

/// What the pair gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairRead {
    /// The floor, and whether its base was set on this read.
    Floor { floor: u64, set: bool },
    /// The counter has been written but its base is gone: deleted.
    BaseDeleted,
    /// Nothing is written yet and this boot could not start it: no approval,
    /// a define the TPM refused, or an index of the firmware.
    NotStarted,
    /// Another system defined one of the two.
    Taken,
    /// The pair was written, in whole or half, and gives no floor.
    Broken,
    /// The TPM did not answer, and nothing it said tells of a floor.
    Silent,
}

/// What the base index found beside the counter means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseStart {
    /// The base of the loader; `written` once the policy wrote it.
    Use { written: bool },
    /// No base and a counter never written: a new pair, define the base.
    Define,
    /// No base beside a written counter: it was deleted.
    Deleted,
    /// Another definition: the floor cannot be read from it.
    Unusable,
}

/// The rule, for each base found and whether the counter was written.
pub fn base_start(counter_written: bool, base: Found) -> BaseStart {
    match base {
        Found::Ours { written } => BaseStart::Use { written },
        Found::Absent if counter_written => BaseStart::Deleted,
        Found::Absent => BaseStart::Define,
        Found::Foreign | Found::Firmware | Found::Silent => BaseStart::Unusable,
    }
}

/// No floor; `started`: some of the pair was written before.
fn none(started: bool) -> PairRead {
    if started {
        PairRead::Broken
    } else {
        PairRead::NotStarted
    }
}

/// What an index that is not the one of the loader makes of the pair.
fn without(found: Found, started: bool) -> PairRead {
    match found {
        Found::Foreign => PairRead::Taken,
        Found::Silent if !started => PairRead::Silent,
        Found::Silent => PairRead::Broken,
        Found::Firmware | Found::Absent | Found::Ours { .. } => none(started),
    }
}

/// The pair read over `submit`: the index of the counter ready, then the base,
/// defined before the first increment of the counter, then the floor.
pub fn pair_read_with(mut submit: impl Submit, policy: &Policy, p: Pair) -> PairRead {
    let auth = auth_policy(&policy.key_name());
    let counter_public = nv_public(p.counter, COUNTER_ATTRIBUTES, &auth);
    let base_public = nv_public(p.base, BASE_ATTRIBUTES, &auth);
    let counter = ours(&mut submit, p.counter, &counter_public);
    let base_found = found(&mut submit, p.base, &base_public);
    let counter_written = match counter {
        Ok(written) => written,
        Err(other) => return without(other, base_found == Found::Ours { written: true }),
    };
    let base_written = match base_start(counter_written, base_found) {
        BaseStart::Use { written } => written,
        BaseStart::Define if ran(&mut submit, &define(&base_public)) => false,
        BaseStart::Define => return PairRead::NotStarted,
        BaseStart::Deleted => return PairRead::BaseDeleted,
        BaseStart::Unusable => return without(base_found, counter_written),
    };
    let Some(value) = counter_value(&mut submit, policy, p) else {
        return none(counter_written || base_written);
    };
    match base(&mut submit, policy, base_written, value, p) {
        Some((value, b, set)) => PairRead::Floor { floor: value - b, set },
        /* The counter is written by now, so the pair is started in part. */
        None => PairRead::Broken,
    }
}
