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
//! Refusals said once: a caller that asks again and again of a disk that is
//! not there would fill the log with one line. The first refusal for each
//! reason is said, the rest are counted, and the counts are given when the
//! answer comes at last. Pure; kernel_proofs::refusal_tally.

/// More reasons than any one source gives; a reason past them is said each
/// time rather than lost.
const REASONS: usize = 16;

pub(super) struct Tally<R> {
    seen: [Option<(R, u32)>; REASONS],
}

impl<R: Copy + PartialEq> Tally<R> {
    pub(super) const fn new() -> Self {
        Self { seen: [const { None }; REASONS] }
    }

    /// One refusal for `why`: true when it is the first since the last answer
    /// and is to be said.
    pub(super) fn refused(&mut self, why: R) -> bool {
        for slot in &mut self.seen {
            match slot {
                Some((r, again)) if *r == why => {
                    *again = again.saturating_add(1);
                    return false;
                }
                Some(_) => {}
                None => {
                    *slot = Some((why, 0));
                    return true;
                }
            }
        }
        true
    }

    /// An answer came: each reason with how often it was given beyond the
    /// line that said it, and the tally starts over.
    pub(super) fn answered(&mut self) -> impl Iterator<Item = (R, u32)> {
        let seen = core::mem::replace(&mut self.seen, [const { None }; REASONS]);
        seen.into_iter().flatten().filter(|&(_, again)| again > 0)
    }
}
