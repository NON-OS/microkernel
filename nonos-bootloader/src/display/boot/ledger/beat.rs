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

//! The verdict of a verified boot: the whole mark lit and every line filled,
//! left on the display until setup or the kernel takes it.

use super::clock;
use super::mirror;
use super::model::{Outcome, LINES};
use super::state::LIVE;
use super::view::draw;

/// Take the verdict when every check has passed and none was taken yet.
pub fn settle() {
    let mut live = LIVE.lock();
    if !live.started || live.ledger.outcome != Outcome::Running || live.ledger.passed() != LINES {
        return;
    }
    live.ledger.elapsed_ms = clock::elapsed();
    live.ledger.outcome = Outcome::Verified;
    mirror::verdict(&live.ledger);
    draw(&live.ledger);
}
