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

//! The power-off wipe's walk of the runs the quarantine holds: which are
//! scrubbed, and when the walk gives up. Pure, so kernel_proofs runs it.

use super::lent::Held;

/// Every run held handed to `scrub`, under the lock `take` gets; `any` false
/// when nothing was ever held. False when `take` got it no sooner than
/// `again` said to stop trying, and nothing was scrubbed.
pub(crate) fn scrub_runs<G: core::ops::Deref<Target = Held>>(
    any: bool,
    mut take: impl FnMut() -> Option<G>,
    mut scrub: impl FnMut(u64, u64),
    mut again: impl FnMut() -> bool,
) -> bool {
    if !any {
        return true;
    }
    loop {
        if let Some(held) = take() {
            held.runs().for_each(|(start, len)| scrub(start, len));
            return true;
        }
        if !again() {
            return false;
        }
    }
}
