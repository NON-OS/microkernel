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

//! What a stop is said to have left of the disk, in every state it can stop.

use install_screen_proofs::install::job::finish::before_system;
use install_screen_proofs::install::ui::screens::failed_advice::{advice, Advice, Stop, Update};
use install_screen_proofs::install::ui::screens::failed_text::*;
use nonos_disk::{Attempt, SinkError, ToolsError, WriteError};

/// Whether the table is complete, and how far an update had come.
fn every() -> impl Iterator<Item = (bool, Update)> {
    let updates = [Update::No, Update::AtTools, Update::AtSystem];
    [false, true].into_iter().flat_map(move |table| updates.map(|u| (table, u)))
}

#[test]
fn each_stop_gets_the_advice_of_its_disk() {
    for (table, update) in every() {
        assert_eq!(advice(Stop::Swapped, true, table, update), Advice::Swapped);
        assert_eq!(advice(Stop::Swapped, false, table, update), Advice::SwappedBefore);
        assert_eq!(advice(Stop::Kept, false, table, update), Advice::Kept);
        assert_eq!(advice(Stop::Other, false, table, update), Advice::Untouched);
        assert_eq!(advice(Stop::Lost, false, table, update), Advice::Untouched);
        // Whatever it stopped on, a write that was sent is not denied.
        let other = advice(Stop::Other, true, table, update);
        assert_eq!(advice(Stop::Kept, true, table, update), other);
    }
    assert_eq!(advice(Stop::Lost, true, false, Update::No), Advice::Lost);
    assert_eq!(advice(Stop::Lost, true, false, Update::AtSystem), Advice::UpdateReadback);
    assert_eq!(advice(Stop::Other, true, true, Update::No), Advice::Readback);
    assert_eq!(advice(Stop::Other, true, false, Update::No), Advice::Table);
    assert_eq!(advice(Stop::Other, true, true, Update::AtSystem), Advice::UpdateReadback);
    assert_eq!(advice(Stop::Other, true, false, Update::AtSystem), Advice::UpdateStopped);
    for stop in [Stop::Kept, Stop::Lost, Stop::Other] {
        assert_eq!(advice(stop, true, false, Update::AtTools), Advice::UpdateTools);
    }
}

/// Each account of the disk and its advice, one by one: a complete disk that
/// failed its read-back, or an update that did, is not one that holds what
/// it held.
#[test]
fn each_advice_says_what_it_is_for() {
    let said = |a: Advice| match a {
        Advice::Swapped => (SWAPPED, RETRY_SWAPPED),
        Advice::SwappedBefore => (SWAPPED_BEFORE, RETRY_SWAPPED),
        Advice::Kept => (KEPT, RETRY_OTHER),
        Advice::Untouched => (UNTOUCHED, RETRY_OTHER),
        Advice::Lost => (LOST, RETRY_READBACK),
        Advice::Readback => (READBACK, RETRY_READBACK),
        Advice::Table => (STOPPED, RETRY_TABLE),
        Advice::UpdateReadback => (UPDATE_READBACK, RETRY_UPDATE_READBACK),
        Advice::UpdateStopped => (UPDATE_STOPPED, RETRY_UPDATE),
        Advice::UpdateTools => (UPDATE_TOOLS, RETRY_UPDATE_TOOLS),
    };
    for stop in [Stop::Swapped, Stop::Kept, Stop::Lost, Stop::Other] {
        for (table, update) in every() {
            for sent in [false, true] {
                let a = advice(stop, sent, table, update);
                assert_eq!(a.said(), said(a), "{a:?}");
                assert_eq!(a.said().0.contains("Nothing was written"), !sent, "{a:?}, sent {sent}");
                assert_eq!(a.gone(), stop == Stop::Swapped);
            }
        }
    }
}

#[test]
fn each_error_of_the_writer_is_the_stop_it_is() {
    let of = |e| Stop::of(Some(e));
    assert_eq!(of(WriteError::TargetChanged), Stop::Swapped);
    assert_eq!(of(WriteError::TargetKept), Stop::Kept);
    assert_eq!(of(WriteError::Mismatch { lba: 9 }), Stop::Lost);
    assert_eq!(of(WriteError::Tools(ToolsError::Mismatch { lba: 9 })), Stop::Lost);
    assert_eq!(of(WriteError::Sink(SinkError(-5))), Stop::Other);
    assert_eq!(Stop::of(None), Stop::Other);
}

/// Only a job that wrote toolchains and nothing else left the system it found.
#[test]
fn an_update_left_the_old_system_only_before_its_first_other_write() {
    assert!(before_system(None) && before_system(Some(Attempt::Tools)));
    let write = Attempt::Write { lba: 9, sectors: 1 };
    let flushes = [Attempt::FlushUpdateInvalidation, Attempt::FlushUpdatePayload, Attempt::Flush];
    for last in flushes.into_iter().chain([write]) {
        assert!(!before_system(Some(last)), "{last:?}");
    }
}
