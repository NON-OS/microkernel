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

//! The rollback floor pair as the TPM holds it, for a screen that says so.
//! NV_ReadPublic and NV_Read alone: nothing is defined, raised or written,
//! and nothing here decides a boot (pair_read.rs and floor_rule.rs do). Pure.

use super::floor_cmd::{floor_read, FloorRead};
use super::name_check::{found, Found};
use super::pair::{nv_public, Pair, BASE_ATTRIBUTES, COUNTER_ATTRIBUTES};
use super::pair_cmd::read;
use super::policy_digest::auth_policy;
use super::submit::{send, Submit};

/// What stands in the TPM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairState {
    /// The pair of the loader, and the floor it holds.
    Kept(u64),
    /// No pair, or one not written yet.
    NotStarted,
    /// A written counter whose base is gone.
    BaseDeleted,
    /// Another definition at an index, or a TPM that does not answer.
    Unreadable,
}

impl PairState {
    /// Whether a boot finds the floor or begins it, which takes an approval
    /// that covers its PCR 4.
    pub fn comes(self, covered: bool) -> bool {
        match self {
            Self::Kept(_) => true,
            Self::NotStarted => covered,
            Self::BaseDeleted | Self::Unreadable => false,
        }
    }

    /// The words of the screen, and the floor after them.
    pub fn words(self) -> (&'static [u8], Option<u64>) {
        match self {
            Self::Kept(floor) => (b"Kept in the TPM at ", Some(floor)),
            Self::NotStarted => (b"Not started in this TPM", None),
            Self::BaseDeleted => (b"Its base was deleted from the TPM", None),
            Self::Unreadable => (b"The TPM holds none that can be read", None),
        }
    }
}

/// The pair `p` under the policy key named `key_name`.
pub fn pair_state_with(mut submit: impl Submit, key_name: &[u8; 34], p: Pair) -> PairState {
    let auth = auth_policy(key_name);
    let counter = found(&mut submit, p.counter, &nv_public(p.counter, COUNTER_ATTRIBUTES, &auth));
    let base = found(&mut submit, p.base, &nv_public(p.base, BASE_ATTRIBUTES, &auth));
    match (counter, base) {
        (Found::Foreign | Found::Firmware | Found::Silent, _)
        | (_, Found::Foreign | Found::Firmware | Found::Silent) => PairState::Unreadable,
        (Found::Ours { written: true }, Found::Absent) => PairState::BaseDeleted,
        (Found::Ours { written: true }, Found::Ours { written: true }) => {
            match (value(&mut submit, p.counter), value(&mut submit, p.base)) {
                (Some(c), Some(b)) if b <= c => PairState::Kept(c - b),
                _ => PairState::Unreadable,
            }
        }
        _ => PairState::NotStarted,
    }
}

fn value(submit: &mut impl Submit, index: u32) -> Option<u64> {
    let (r, n) = send(submit, &read(index))?;
    match floor_read(&r, n) {
        FloorRead::Value(v) => Some(v),
        _ => None,
    }
}
