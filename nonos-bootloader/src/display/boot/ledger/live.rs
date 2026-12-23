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

//! The ledger the loader draws as it boots: each stage the loader reports
//! marks its line running, passed or refused, and the checks note the value
//! they found. Every event redraws only the band of the mark and the lines,
//! settled: the live boot waits on no animation. The one beat, the light
//! across the verified mark, runs where the full boot held the proofs panel.

use super::model::{Outcome, Status, LINES};
use super::state::{IMAGE, LIVE, MEASURE, PROOF, SIGNATURE};
use super::{clock, draw_band, draw_ledger, mirror};
use crate::display::boot::stage::StageStatus;
use crate::display::constants::{
    STAGE_BLAKE3_HASH, STAGE_ED25519_VERIFY, STAGE_ELF_PARSE, STAGE_ZK_VERIFY,
};
use crate::display::gop::get_dimensions;
use crate::display::text::Text;
use crate::display::version::version_label;

/// Whether the ledger is the boot screen.
pub fn on() -> bool {
    LIVE.lock().on
}

/// Make the ledger the boot screen and draw it whole.
pub fn start() {
    let mut live = LIVE.lock();
    *live = super::state::INITIAL;
    let (w, h) = get_dimensions();
    let t = Text::new().push(version_label().as_bytes()).push(b" \xB7 GOP ");
    live.ledger.telemetry = t.dec(w as u64).push(b"\x02").dec(h as u64);
    live.on = true;
    live.mirror = true;
    mirror::heading();
    draw_ledger(&live.ledger);
}

/// Follow the checks for the serial mirror alone, when the ledger is not
/// the boot screen: a quiet boot, or no display.
pub fn track() {
    let mut live = LIVE.lock();
    if live.on || live.mirror {
        return;
    }
    *live = super::state::INITIAL;
    live.mirror = true;
    mirror::heading();
}

/// Redraw the whole ledger, after another screen covered it.
pub fn redraw() {
    let live = LIVE.lock();
    if live.on {
        draw_ledger(&live.ledger);
    }
}

fn line_of(stage: u8) -> Option<usize> {
    match stage {
        STAGE_BLAKE3_HASH => Some(MEASURE),
        STAGE_ED25519_VERIFY => Some(SIGNATURE),
        STAGE_ZK_VERIFY => Some(PROOF),
        STAGE_ELF_PARSE => Some(IMAGE),
        _ => None,
    }
}

/// A stage the loader reported, on its line.
pub fn stage(stage: u8, status: StageStatus) {
    if let Some(i) = line_of(stage) {
        event(i, status);
    }
}

/// Line `i` takes `status`, and the band is drawn again.
pub fn event(i: usize, status: StageStatus) {
    let mut live = LIVE.lock();
    if !(live.on || live.mirror) || i >= LINES {
        return;
    }
    let on = live.on;
    if live.ledger.outcome != Outcome::Running {
        return;
    }
    if live.ledger.lines[i].status == Status::Unchecked
        && matches!(status, StageStatus::Running | StageStatus::Success)
    {
        return;
    }
    match status {
        StageStatus::Unchecked => live.ledger.lines[i].status = Status::Unchecked,
        StageStatus::Running => {
            live.ledger.lines[i].status = Status::Running;
            if on {
                draw_band(&live.ledger);
            }
            live.started[i] = clock::mark();
            return;
        }
        StageStatus::Success => {
            live.ledger.lines[i].ms = clock::since(live.started[i]);
            live.ledger.lines[i].status = Status::Passed;
            mirror::settled(&live.ledger, i, clock::elapsed());
        }
        StageStatus::Failed => {
            live.ledger.lines[i].status = Status::Refused;
            live.ledger.outcome = Outcome::Refused(i);
            let at = clock::elapsed();
            mirror::settled(&live.ledger, i, at);
            mirror::verdict(&live.ledger, at);
        }
        StageStatus::Pending => {}
    }
    if on {
        draw_band(&live.ledger);
    }
}

/// The value line `i` found, shown when it passes.
pub fn note(i: usize, value: Text) {
    if let Some(l) = LIVE.lock().ledger.lines.get_mut(i) {
        l.value = value;
    }
}
