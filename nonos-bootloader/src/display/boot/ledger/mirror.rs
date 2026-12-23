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

//! The checks on the serial console, as they settle: the heading when they
//! start, each check with its measured time when it passes or refuses, and
//! the verdict with the time to it. Filled from the ledger, which holds
//! only what the checks found.

use super::model::{Ledger, Outcome as LedgerOutcome, Status};
use crate::display::term::serial::{Serial, PRESENT};
use crate::display::tui::model::{Check, Outcome, Release, State, Verify};
use crate::display::tui::text;
use crate::display::version::{version, CHANNEL};

fn release() -> Release<'static> {
    Release { version: version(), channel: CHANNEL }
}

/// The heading, once the checks start.
pub(super) fn heading() {
    if PRESENT {
        text::verify_heading(&mut Serial, &release());
    }
}

fn state(s: Status) -> State {
    match s {
        Status::Pending => State::Pending,
        Status::Running => State::Running,
        Status::Unchecked => State::Unchecked,
        Status::Passed => State::Passed,
        Status::Refused => State::Refused,
    }
}

/// Line `i` of `l` as it settled, `at_ms` since the loader clock started.
pub(super) fn settled(l: &Ledger, i: usize, at_ms: u32) {
    let Some(line) = l.lines.get(i) else { return };
    if !PRESENT {
        return;
    }
    let st = state(line.status);
    let c = Check {
        label: line.label,
        value: line.value.as_bytes(),
        state: st,
        ms: (st == State::Passed).then_some(line.ms),
        at_ms: Some(at_ms),
    };
    text::check(&mut Serial, &c);
}

/// The verdict: how many checks passed and the time to it.
pub(super) fn verdict(l: &Ledger, elapsed_ms: u32) {
    if !PRESENT {
        return;
    }
    let outcome = match l.outcome {
        LedgerOutcome::Running => Outcome::Running,
        LedgerOutcome::Verified => Outcome::Verified,
        LedgerOutcome::Refused(i) => Outcome::Refused(i),
    };
    let checks: [Check<'_>; super::model::LINES] = core::array::from_fn(|i| {
        let line = &l.lines[i];
        Check { label: line.label, value: b"", state: state(line.status), ms: None, at_ms: None }
    });
    let v = Verify {
        release: release(),
        checks: &checks,
        outcome,
        elapsed_ms: Some(elapsed_ms),
        display: None,
    };
    text::summary(&mut Serial, &v);
}
