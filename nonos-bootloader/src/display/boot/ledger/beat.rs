// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The verdict once the checks are done, left on the display until setup or
//! the kernel takes it. The mark is lit whole only when every check passed.

use super::clock;
use super::mirror;
use super::model::Outcome;
use super::state::LIVE;
use super::view::draw;

/// Take the verdict when no check is left and none refused.
pub fn settle() {
    let mut live = LIVE.lock();
    if !live.started || live.ledger.outcome != Outcome::Running || !live.ledger.settled() {
        return;
    }
    live.ledger.elapsed_ms = clock::elapsed();
    live.ledger.outcome = Outcome::Verified;
    /* A slow display takes long to draw: the serial console and the kernel
     * come after the last row of it. */
    draw(&live.ledger);
    mirror::verdict(&live.ledger);
}
