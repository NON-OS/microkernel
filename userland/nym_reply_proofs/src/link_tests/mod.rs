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

//! net.nym's gateway link: when to dial, when to stop, and what a gateway's
//! clear-text frames mean. A gateway that registers net.nym and then refuses
//! what it seals (a key mismatch) either closes the link at the first sealed
//! send or answers each frame with an error and reads on. The integration
//! boot showed net.nym redialling such a gateway forever, about every
//! 400 ms, and the machine all but stopped.

mod frames;
mod links;
mod network_back;
mod refusals;
mod refusing;
mod waits;

/// The serve loop's idle tick.
const TICK_MS: i64 = 400;
/// A dial, registration included, and the first send failing.
const LINK_MS: i64 = 1_500;
/// Ten minutes of a refusing gateway.
const TEN_MINUTES: i64 = 600_000;

/// The rule before: a lost link reset the backoff, so every link that
/// registered was redialled on the next tick.
pub(super) fn old_rule(span: i64) -> u32 {
    (span / (LINK_MS + TICK_MS)) as u32 + 1
}
