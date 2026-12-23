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

//! The one beat of a verified boot: the ledger collapses to VERIFIED and
//! the elapsed time, and a light crosses the whole mark once, over 600 ms.
//! It runs where the full boot held the proofs panel for 1.5 s.

use super::clock;
use super::draw_band;
use super::mirror;
use super::model::{Outcome, LINES};
use super::state::{Live, LIVE};

/// Frames of the light, 20 ms apart: 600 ms.
const FRAMES: u32 = 30;
const FRAME_US: usize = 20_000;

/// Run the beat, waiting with `stall`; with a still look, only its end. Returns whether the ledger was the
/// boot screen; when it was not, nothing is drawn.
pub fn verified(stall: impl Fn(usize)) -> bool {
    let mut frame = {
        let mut live = LIVE.lock();
        let settles = settle_in(&mut live);
        if !live.on {
            return false;
        }
        if !settles {
            return true;
        }
        live.ledger
    };
    let still = crate::display::look::still();
    for f in (0..=FRAMES).filter(|_| !still) {
        frame.sweep = Some(f * 1000 / FRAMES);
        draw_band(&frame);
        if f < FRAMES {
            stall(FRAME_US);
        }
    }
    frame.sweep = None;
    draw_band(&frame);
    true
}

/// The verdict once every check has passed, for the serial mirror, with
/// nothing drawn: the boots that show no ledger (quiet, or no display).
pub fn settle() {
    settle_in(&mut LIVE.lock());
}

/// Take the verdict when every check has passed and none was taken yet.
/// Returns whether it was taken now.
fn settle_in(live: &mut Live) -> bool {
    let settles = live.ledger.outcome == Outcome::Running && live.ledger.passed() == LINES;
    if settles && (live.on || live.mirror) {
        live.ledger.elapsed_ms = clock::elapsed();
        live.ledger.outcome = Outcome::Verified;
        mirror::verdict(&live.ledger, live.ledger.elapsed_ms);
    }
    settles
}
