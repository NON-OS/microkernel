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

//! The protected pair read whole, and a pair somebody took apart told from a
//! new TPM (NKA-2026-006).
//!
//! The base is defined before the counter is first incremented, and written
//! after it. So a written counter without a base means the base was deleted,
//! and a written base without a written counter that the counter was: started
//! again, that counter would stand above every value it held, and the floor
//! above every release there is. Before the installer seals the owner, either
//! needs only the empty owner password. The loader refuses both. A base that
//! was deleted and defined again reads like a start cut off by a power loss;
//! the floor shadow of the data volume tells the two apart, for only a floor
//! that ran leaves one above 0. A TPM clear deletes both indices, so the pair
//! starts again as on a new TPM and the shadow holds the floor meanwhile
//! (floor_rule.rs): that clear is the way back.

use super::authorize::Policy;
use super::floor_seq::{base, counter_value, raise_with, ran, Submit};
use super::name_check::{found, Found};
use super::pair::{define, nv_public, Pair, BASE_ATTRIBUTES, COUNTER_ATTRIBUTES};
use super::policy_digest::auth_policy;

#[path = "base_start.rs"]
mod base_start;
pub use base_start::{base_start, BaseStart};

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

/// The pair read over `submit`: both looked at, then the index of the counter
/// ready, then the base, defined before the first increment of the counter,
/// then the floor.
pub fn pair_read_with(mut submit: impl Submit, policy: &Policy, p: Pair) -> PairRead {
    let auth = auth_policy(&policy.key_name());
    let counter_public = nv_public(p.counter, COUNTER_ATTRIBUTES, &auth);
    let base_public = nv_public(p.base, BASE_ATTRIBUTES, &auth);
    let counter_found = found(&mut submit, p.counter, &counter_public);
    let base_found = found(&mut submit, p.base, &base_public);
    let base_there = base_found == Found::Ours { written: true };
    if base_there && matches!(counter_found, Found::Absent | Found::Ours { written: false }) {
        return PairRead::Broken;
    }
    let counter_written = match base_start::ready(&mut submit, counter_found, &counter_public) {
        Ok(written) => written,
        Err(other) => return without(other, base_there),
    };
    let base_written = match base_start(counter_written, base_found) {
        BaseStart::Use { written: false } if counter_written && p.kept => {
            return PairRead::BaseDeleted
        }
        BaseStart::Use { written } => written,
        BaseStart::Define if ran(&mut submit, &define(&base_public)) => false,
        BaseStart::Define => return PairRead::NotStarted,
        BaseStart::Deleted => return PairRead::BaseDeleted,
        BaseStart::Unusable => return without(base_found, counter_written),
    };
    let Some(value) = counter_value(&mut submit, policy, p) else {
        return none(counter_written);
    };
    match base(&mut submit, policy, base_written, value, p) {
        Some((value, b, set)) => PairRead::Floor { floor: value - b, set },
        /* The counter is written by now, so the pair is started in part. */
        None => PairRead::Broken,
    }
}

/// Raise the floor of the boot pair `p` to `target`. A pair taken apart is no
/// floor to raise, in the modes whose boot goes on without one either.
pub fn raise_pair(mut submit: impl Submit, policy: &Policy, p: Pair, target: u64) -> bool {
    matches!(pair_read_with(&mut submit, policy, p), PairRead::Floor { .. })
        && raise_with(submit, policy, target)
}
