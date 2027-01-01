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

//! Rescaling a count from one rate to another. Pure, so the proofs run it.

/// `count` units at `from` a second, as units at `to` a second, rounded
/// down. Whole seconds and the rest are scaled apart: `count * to` alone
/// passes 64 bits within minutes of power-on (768 s at 24 MHz in
/// nanoseconds), and a clock held at that limit never moves again. 0 when
/// `from` is 0, a rate nobody knows.
pub const fn scale(count: u64, from: u64, to: u64) -> u64 {
    if from == 0 {
        return 0;
    }
    let whole = (count / from).saturating_mul(to);
    // The rest is under a second: its product fits for any two rates whose
    // own product does, which every 32-bit CNTFRQ_EL0 and nanoseconds do.
    whole.saturating_add((count % from).saturating_mul(to) / from)
}
