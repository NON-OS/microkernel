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

//! Whether the relays held carry every HSDir the consensus names. A
//! directory is Ready once its first batch of microdescriptors can draw a
//! path, and the rest come in behind it, one batch a turn. An onion lookup
//! builds its ring from the relays held (onion/ring.rs): a ring lacking
//! most HSDirs names others than those that hold the descriptor, so a
//! lookup waits until every batch has been asked for. A refresh keeps the
//! whole set it had until the new one is whole. Pure, so the proofs read it.

use super::batch::PER_REQUEST;

/// Whether the ring is whole: `asked` batches of the `missing` entries
/// whose microdescriptor was not held have been asked for.
pub fn ring_whole(refreshing: bool, asked: usize, missing: usize) -> bool {
    refreshing || asked >= missing.div_ceil(PER_REQUEST)
}

/// Whether a turn of the directory asks for the next batch while Ready.
pub fn widens(ready: bool, refreshing: bool, asked: usize, missing: usize) -> bool {
    ready && !ring_whole(refreshing, asked, missing)
}
