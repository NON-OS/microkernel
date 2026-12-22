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

//! The numbers the reply block budget is kept within, each with why.

/// Blocks the far end holds back and will not spend.
pub const RESERVE: u32 = 10;

/// Blocks a request carries while the far end holds fewer than
/// `HIGH_WATER`.
pub const PER_REQUEST: u32 = 24;

/// Past this many held, requests carry none. Each block is a kilobyte on the
/// wire, and blocks the far end never spends only pile up there.
pub const HIGH_WATER: u32 = 300;

/// While answers are arriving and the far end is believed to hold fewer
/// than this, more are sent unasked.
///
/// The estimate counts blocks the far end has already spent on packets
/// still crossing the mixnet, and a top up takes a crossing to arrive, so
/// low has to mean low enough to last two crossings: about fifty packets a
/// second for a second each way, on top of the reserve.
pub const LOW_WATER: u32 = RESERVE + 100;

/// How many are sent unasked: more than the far end spends in the spacing
/// below, so a steady answer is never left waiting on its reserve.
pub const TOP_UP: u32 = 100;

/// The most sent in answer to one request for more. A requester asks for
/// what its queue needs, up to its own maximum of a hundred.
pub const ANSWER_MAX: u32 = 100;

/// The fewest sent in answer to one, so a request for very few still leaves
/// the far end room past its reserve.
pub const ANSWER_MIN: u32 = 20;

/// The least time between two unasked top ups. One is already on its way
/// for this long, and the count it added is what the next decision reads.
pub const SPACING_MS: i64 = 1_000;
