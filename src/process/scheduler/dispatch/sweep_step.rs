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

//! One sleeper the tick sweep found past its deadline. Pure over what it is
//! handed, so a model checker runs it against wakes and keepers on other
//! CPUs (wake_slot_proofs).

/// The sleeper `pid` whose deadline `at` passed: the deadline is taken out
/// of the table, the wake tried, and the deadline put back unless the wake
/// was made, so a sleeper leaves the table only for a wake that ended its
/// sleep. A wake left for later (`try_wake::try_wake_process` keeps one when
/// a state lock is busy) took the deadline with it, and once that kept wake
/// went unmade nothing ended the sleep but the next message or interrupt:
/// a driver parked on its interrupt slept until a caller's call ran out.
/// Returns whether the wake was made.
pub(super) fn due(
    (pid, at): (u32, u64),
    take: impl FnOnce(u32),
    wake: impl FnOnce(u32) -> bool,
    keep: impl FnOnce(u32, u64),
) -> bool {
    take(pid);
    let woke = wake(pid);
    if !woke {
        keep(pid, at);
    }
    woke
}
