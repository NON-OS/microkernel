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

//! The Intel security advisories a TCB level names, `INTEL-SA-<number>`,
//! held by number, sorted and without repeats, in a fixed set a verdict
//! can carry by value.

use super::policy::{TcbGrade, TdxRefusal, TdxVerdict};

/// The most advisories one verdict carries. The platform and module levels
/// Intel served on 2026-12-10 name at most 23 and 5.
pub const ADVISORIES_MAX: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Advisories {
    ids: [u32; ADVISORIES_MAX],
    len: usize,
}

/// The empty set.
pub const EMPTY: Advisories = Advisories { ids: [0; ADVISORIES_MAX], len: 0 };

impl Default for Advisories {
    fn default() -> Self {
        EMPTY
    }
}

impl Advisories {
    /// The advisory numbers, in ascending order.
    pub fn ids(&self) -> &[u32] {
        self.ids.get(..self.len).unwrap_or(&[])
    }

    /// Adds `id`; false when the set is full and `id` is not in it.
    pub fn insert(&mut self, id: u32) -> bool {
        let at = match self.ids().binary_search(&id) {
            Ok(_) => return true,
            Err(at) => at,
        };
        if self.len == ADVISORIES_MAX {
            return false;
        }
        self.ids.copy_within(at..self.len, at + 1);
        self.ids[at] = id;
        self.len += 1;
        true
    }

    /// Adds every id of `ids`; false when one does not fit.
    pub fn extend(&mut self, ids: &[u32]) -> bool {
        ids.iter().all(|id| self.insert(*id))
    }

    /// Whether any advisory here is one of `refused`.
    pub fn any_of(&self, refused: &[u32]) -> bool {
        self.ids().iter().any(|id| refused.contains(id))
    }
}

/// The number of an advisory id, `INTEL-SA-` and one to eight digits.
pub fn number(id: &[u8]) -> Option<u32> {
    let digits = id.strip_prefix(b"INTEL-SA-")?;
    if digits.is_empty() || digits.len() > 8 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    digits.iter().try_fold(0u32, |n, d| n.checked_mul(10)?.checked_add(u32::from(d - b'0')))
}

/// `v` joined with the grade and advisories of the quoting enclave: the
/// worse of the two grades and every advisory of both, or `QeIdentity`
/// when they do not fit one set.
pub fn join_qe(v: TdxVerdict, grade: TcbGrade, qe: &Advisories) -> Result<TdxVerdict, TdxRefusal> {
    let mut advisories = v.advisories;
    if !advisories.extend(qe.ids()) {
        return Err(TdxRefusal::QeIdentity);
    }
    Ok(TdxVerdict { tcb: v.tcb.max(grade), advisories, ..v })
}
