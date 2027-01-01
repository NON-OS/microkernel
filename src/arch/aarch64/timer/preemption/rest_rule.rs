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

//! When the tick of a CPU with nothing to run may come later, and how many
//! ticks it then missed. In counter ticks. Pure, so the proofs run it.

/// The compare value of a CPU going idle at `now` whose tick is due at
/// `due`: `rest` from now. `None` leaves the timer alone: the tick is due
/// already, or comes no sooner than that anyway.
pub const fn stretched(due: u64, now: u64, rest: u64) -> Option<u64> {
    let late = now.saturating_add(rest);
    if due > now && late > due {
        Some(late)
    } else {
        None
    }
}

/// The ticks that fell due from `due` to `now`, one each `period`, and when
/// the next one does: on the grid the CPU ticked on before it rested.
pub const fn behind(due: u64, now: u64, period: u64) -> (u64, u64) {
    if now < due || period == 0 {
        return (0, due);
    }
    let missed = (now - due) / period + 1;
    (missed, due.saturating_add(missed.saturating_mul(period)))
}
