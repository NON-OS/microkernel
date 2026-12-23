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

//! The screen of an install that stopped, in each way it can.

use install_screen_proofs::install::job::removal;
use install_screen_proofs::install::state::{Choice, Screen, State};
use nonos_disk::{RemoveError, SinkError, WriteError};

use super::chosen::{remove, update};
use super::written::done;
use super::{case, Case};
use crate::machine::state;

pub const STOPPED: &[Case] = &[
    case("11_stopped", true, || stopped(state(Screen::Failed), true, false)),
    case("11_stopped_read_back", true, || stopped(state(Screen::Failed), false, true)),
    case("11_stopped_update", true, || stopped(update(Choice::Update, true, ""), true, false)),
    case("11_stopped_swapped", true, || by(WriteError::TargetChanged, true)),
    case("11_stopped_swapped_before", false, || by(WriteError::TargetChanged, false)),
    case("11_stopped_kept", false, || by(WriteError::TargetKept, false)),
    case("11_stopped_table_read", true, || stopped(state(Screen::Failed), false, false)),
    case("11_stopped_update_read_back", true, || {
        stopped(update(Choice::Update, true, ""), true, true)
    }),
    case("11_stopped_update_toolchains", true, || {
        let mut s = stopped(update(Choice::Update, true, ""), true, false);
        let o = s.outcome.as_mut().expect("made above");
        (o.old_system, o.request) = (true, Some("the copy of the toolchains".into()));
        s
    }),
    case("11_stopped_remove", true, || unremoved(RemoveError::Sink(SinkError(-5)))),
    case("11_stopped_remove_before", false, || unremoved(RemoveError::Unread)),
    case("11_stopped_early", false, || State {
        notice: Some("no plan was made for this disk".into()),
        ..state(Screen::Failed)
    }),
];

/// Stopped by an error, before the table when `early`.
fn stopped(s: State, early: bool, mismatch: bool) -> State {
    let mut s = done(s, None);
    s.screen = Screen::Failed;
    let o = s.outcome.as_mut().expect("made above");
    if early {
        (o.disk_guid, o.partition_guid) = ([b'-'; 36], [b'-'; 36]);
        o.bytes_written = 402_653_184;
    }
    o.stopped_by = mismatch.then_some(WriteError::Mismatch { lba: 1_953_521_664 });
    (o.error, o.request, o.status) = if mismatch {
        (
            Some("sector 1953521664 did not read back as written, in the boot partition".into()),
            None,
            None,
        )
    } else {
        let request = "write of 64 sectors at LBA 1953401856, in the boot partition's data area";
        (Some("the device refused a request".into()), Some(request.into()), Some(-5))
    };
    s
}

/// A removal of the disk chosen that ended on `e`.
fn unremoved(e: RemoveError) -> State {
    State { screen: Screen::Failed, outcome: Some(removal::stopped(e, 40)), ..remove(Ok(())) }
}

/// The disk in place was not one to write to, by `e`, found after the first
/// write was `sent` or before it.
fn by(e: WriteError, sent: bool) -> State {
    let mut s = stopped(state(Screen::Failed), true, false);
    let o = s.outcome.as_mut().expect("made above");
    (o.sent, o.stopped_by) = (sent, Some(e));
    (o.error, o.request, o.status) = (Some(format!("{e}")), None, None);
    if !sent {
        o.bytes_written = 0;
    }
    s
}
