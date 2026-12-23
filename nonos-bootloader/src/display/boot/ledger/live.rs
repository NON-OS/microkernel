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

//! The ledger the loader fills as it boots: each stage the loader reports
//! marks its line running, passed or refused, and the checks note the value
//! they found. Every event draws the screen again between the checks, never
//! during one, and the time of a check starts after its line is drawn and
//! stops before the next: the live boot waits on no animation.

use super::model::{Outcome, Status, LINES};
use super::state::{IMAGE, LIVE, MEASURE, PROOF, SIGNATURE};
use super::{clock, mirror, view};
use crate::display::boot::stage::StageStatus;
use crate::display::constants::{
    STAGE_BLAKE3_HASH, STAGE_ED25519_VERIFY, STAGE_ELF_PARSE, STAGE_ZK_VERIFY,
};
use crate::display::text::Text;
use crate::display::tui::model::Verify;
use crate::kernel_verify::KernelProof;

/// Follow the checks and draw them. A boot that already follows them keeps
/// what they found: another screen only stood in front of it.
pub fn start() {
    let mut live = LIVE.lock();
    if !live.started {
        live.started = true;
        mirror::heading();
    }
    view::draw(&live.ledger);
}

/// Draw the checks again, when they are followed.
pub fn redraw() {
    let live = LIVE.lock();
    if live.started {
        view::draw(&live.ledger);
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

/// Line `i` takes `status`, and the screen is drawn again.
pub fn event(i: usize, status: StageStatus) {
    let mut live = LIVE.lock();
    if !live.started || i >= LINES || live.ledger.outcome != Outcome::Running {
        return;
    }
    let settled = matches!(live.ledger.lines[i].status, Status::Unchecked | Status::Passed);
    if settled && matches!(status, StageStatus::Running | StageStatus::Success) {
        /* The kernel is loaded and checked again for another entry: nothing
         * the first pass found stands for the second. */
        if i != MEASURE || status == StageStatus::Success {
            return;
        }
        live.ledger.lines.iter_mut().for_each(|l| {
            *l = super::model::Line { value: Text::new(), ms: None, status: Status::Pending, ..*l }
        });
    }
    match status {
        StageStatus::Pending => return,
        StageStatus::Unchecked => {
            let said = live.ledger.lines[i].status == Status::Unchecked;
            live.ledger.lines[i].status = Status::Unchecked;
            if !said {
                mirror::settled(&live.ledger, i, clock::elapsed());
            }
        }
        /* Told again that it runs: the time it took so far stands. */
        StageStatus::Running if live.ledger.lines[i].status == Status::Running => return,
        StageStatus::Running => {
            live.ledger.lines[i].status = Status::Running;
            view::draw(&live.ledger);
            live.since[i] = Some(clock::mark());
            return;
        }
        StageStatus::Success => {
            live.stop(i);
            live.ledger.lines[i].status = Status::Passed;
            mirror::settled(&live.ledger, i, clock::elapsed());
        }
        StageStatus::Failed => {
            live.refuse(i);
            return;
        }
    }
    view::draw(&live.ledger);
}

/// What was made of the proof of the kernel under `root`. With the path alone
/// checked and no STARK the line is not a pass. A refused proof ends its line
/// with no verdict here: the refusal that follows gives it.
pub fn proved(proof: KernelProof, root: &[u8; 32]) {
    match proof {
        KernelProof::Refused => done(PROOF),
        KernelProof::PathOnly => {
            note(PROOF, Text::new().push(b"path only, no STARK"));
            event(PROOF, StageStatus::Unchecked);
        }
        KernelProof::Stark => {
            note(PROOF, Text::new().hex(root));
            event(PROOF, StageStatus::Success);
        }
    }
}

/// A refusal is about to take the screen: the check that is running is the
/// one that refused. Hands `f` the checks, when one of them did.
pub fn refused<R>(f: impl FnOnce(Option<&Verify<'_>>) -> R) -> R {
    let mut live = LIVE.lock();
    if live.started && live.ledger.outcome == Outcome::Running {
        if let Some(i) = live.ledger.lines.iter().position(|l| l.status == Status::Running) {
            live.refuse(i);
        }
    }
    match live.ledger.outcome {
        Outcome::Refused(_) => view::with(&live.ledger, |v| f(Some(v))),
        _ => f(None),
    }
}

impl super::state::Live {
    /// The time check `i` took, kept from the first time it is asked for.
    fn stop(&mut self, i: usize) {
        if let Some(t) = self.since[i].take() {
            self.ledger.lines[i].ms = clock::since(t);
        }
    }

    /// Line `i` refused the boot. The refusal screen shows it, not the ledger.
    fn refuse(&mut self, i: usize) {
        self.stop(i);
        self.ledger.lines[i].status = Status::Refused;
        self.ledger.outcome = Outcome::Refused(i);
        self.ledger.elapsed_ms = clock::elapsed();
        mirror::settled(&self.ledger, i, self.ledger.elapsed_ms);
        mirror::verdict(&self.ledger);
    }
}

/// The work of check `i` is done and did not pass; what becomes of the boot
/// is decided later, and that is not part of its time.
pub fn done(i: usize) {
    let mut live = LIVE.lock();
    if live.started && i < LINES {
        live.stop(i);
    }
}

/// What the running check waits for, in the place of its value.
pub fn waiting(what: &[u8]) {
    let mut live = LIVE.lock();
    if let Some(l) = live.ledger.lines.iter_mut().find(|l| l.status == Status::Running) {
        l.value = Text::new().push(what);
        if live.started {
            view::draw(&live.ledger);
        }
    }
}

/// The value line `i` found, shown when it passes.
pub fn note(i: usize, value: Text) {
    if let Some(l) = LIVE.lock().ledger.lines.get_mut(i) {
        l.value = value;
    }
}
