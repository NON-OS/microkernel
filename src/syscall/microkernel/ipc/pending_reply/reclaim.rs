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

//! The place a call refused for room may take back (push.rs). A place
//! whose call gave up is owed to no one, so a service that never answers
//! no longer stops its caller for good. The late answer then finds no
//! entry: the next call of that caller is not dequeued yet, so the answer
//! is dropped (reply_rule.rs), and an MkIpcReplyTo for it returns ENOENT.
//! Pure, so the host runs it (kernel_proofs::ipc_reply_token).

use super::share::MAX_PER_CALLER;

/// Among the `queued` (caller pid, gave up), oldest first: the oldest whose
/// call gave up, of `caller` while it holds its share, else of any caller.
/// None: every place is owed to a call still waiting.
pub(crate) fn reclaim<I>(mut queued: I, caller: u32) -> Option<usize>
where
    I: Iterator<Item = (u32, bool)> + Clone,
{
    let mine = queued.clone().filter(|(pid, _)| *pid == caller).count();
    let own = mine >= MAX_PER_CALLER;
    queued.position(|(pid, gave_up)| gave_up && (!own || pid == caller))
}
