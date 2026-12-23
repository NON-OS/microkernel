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

//! The ledger as the model the screens draw (display/tui/model.rs), and that
//! model on the display.

use super::model::{Ledger, Outcome as LedgerOutcome, Status, LINES};
use crate::display::boot::quiet::is_quiet;
use crate::display::scenes::{show, Scene};
use crate::display::text::Text;
use crate::display::tui::model::{Check, Outcome, Release, State, Verify};
use crate::display::tui::screen::load;
use crate::display::version::{version, CHANNEL};

pub(super) fn release() -> Release<'static> {
    Release { version: version(), channel: CHANNEL }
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

/// Line `i` of `l`. Its time is there once the check passed or refused.
pub(super) fn check(l: &Ledger, i: usize) -> Check<'_> {
    let line = &l.lines[i];
    let state = state(line.status);
    let settled = matches!(state, State::Passed | State::Refused);
    let ms = line.ms.filter(|_| settled);
    Check { label: line.label, value: line.value.as_bytes(), state, ms, at_ms: None }
}

/// Hand the checks of `l` to `f`.
pub(super) fn with<R>(l: &Ledger, f: impl FnOnce(&Verify<'_>) -> R) -> R {
    let checks: [Check<'_>; LINES] = core::array::from_fn(|i| check(l, i));
    let outcome = match l.outcome {
        LedgerOutcome::Running => Outcome::Running,
        LedgerOutcome::Verified => Outcome::Verified,
        LedgerOutcome::Refused(i) => Outcome::Refused(i),
    };
    let elapsed_ms = l.elapsed_ms;
    f(&Verify { release: release(), checks: &checks, outcome, elapsed_ms, display: None })
}

/// Draw `l`: the mark and a line for each check reached, or on a quiet boot
/// the mark alone and what a key does.
pub(super) fn draw(l: &Ledger) {
    let quiet = is_quiet();
    let release = Text::new().push(b"N\xD8NOS ").push(version());
    let right: &[u8] = match l.outcome {
        LedgerOutcome::Verified => b"Starting the kernel",
        _ if !quiet => release.as_bytes(),
        _ if crate::bootmenu::asked() => b"The boot menu opens when the checks are done",
        _ => b"Any key opens the boot menu",
    };
    with(l, |v| show(Scene::Load, |c, s| load::draw(c, s, v, !quiet, &[], right)));
}
