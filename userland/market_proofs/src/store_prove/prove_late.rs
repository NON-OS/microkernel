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

//! A PROVE the job is too busy to answer in time does not hold the store's
//! window: it is given up after the call's short wait, and the job, which
//! takes it once its heap is had, is followed by STATUS under the id the
//! store sent. Before, the call waited up to three minutes on the UI tick.

use super::proof_event::{Call, Event};
use super::proof_seq::{Phase, DONE, QUEUED};
use super::prove_seq::walk;

const PERFORM: &str = include_str!("../../../capsule_app_store/src/store/proof_perform.rs");

/// Every wait the calls of a run are given, read from their source.
fn waits() -> impl Iterator<Item = u64> {
    PERFORM.lines().filter_map(|l| {
        let rest = l.strip_prefix("const ")?;
        let (name, value) = rest.split_once(": u64 = ")?;
        name.ends_with("_MS").then(|| value.trim_end_matches(';').replace('_', "").parse().ok())?
    })
}

#[test]
fn a_late_prove_is_followed_as_the_job_it_names() {
    let (proving, calls) = walk(Phase::Up, &[Event::ProveLate]);
    assert_eq!(
        (proving, &calls[..]),
        (Phase::Proving { stage: QUEUED, out: false }, &[Call::None][..])
    );
    let (asked, calls) = walk(proving, &[Event::Tick, Event::StatusLate, Event::Tick]);
    assert_eq!(asked, Phase::Proving { stage: QUEUED, out: true });
    assert_eq!(calls, [Call::Status, Call::None, Call::Status]);
    let (fetching, _) = walk(asked, &[Event::Status(Ok((DONE, 1)))]);
    assert_eq!(fetching, Phase::Fetching { at: 0, total: 1 });
}

#[test]
fn no_call_of_a_run_holds_the_window_past_two_seconds() {
    let all: alloc::vec::Vec<u64> = waits().collect();
    assert!(!all.is_empty(), "the waits were read");
    for ms in all {
        assert!(ms <= 2_000, "a call waits {ms} ms on the UI tick");
    }
    assert!(PERFORM.contains("run.job = sent;"), "a late PROVE keeps the id it sent");
}
