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

//! The line over the programs, and the list under it.

use crate::boots::*;
use crate::proofs::census::rule::grew;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::programs::Row;
use crate::proofs::judge::state::State::*;
use crate::proofs::judge::step::{Item, Step};
use crate::proofs::judge::text::after_boot;

fn step(p: Option<Programs>) -> Step {
    line(&Facts { programs: p, ..good() }, &signed(), Item::Programs)
}

fn rows(p: Programs) -> Vec<Row> {
    judged(&Facts { programs: Some(p), ..good() }, &signed()).programs
}

fn plus(p: P) -> Programs {
    programs(&[&CLEAN[..], &[p]].concat())
}

#[test]
fn a_list_of_release_programs_passes_and_claims_no_stark_proof() {
    let s = step(Some(programs(&CLEAN)));
    assert_eq!((s.state, s.word, s.result.as_str()), (Proven, "In the release", "3 programs"));
    assert!(s.reason.ends_with("No STARK proof covers a program."));
    let one = step(Some(programs(&CLEAN[..2])));
    assert_eq!(one.result, "1 program");
}

#[test]
fn one_program_nobody_admitted_fails_the_line_and_leads_the_list() {
    let p = plus(P(9, "rogue", 0x4, None));
    let s = step(Some(p.clone()));
    assert_eq!((s.state, s.result.as_str()), (Failed, "1 program not admitted"));
    let first = &rows(p)[0];
    assert_eq!((first.name.as_str(), first.word), ("rogue", "Not admitted"));
    assert_eq!(first.measurement, None);
}

#[test]
fn a_program_on_a_signature_alone_is_named_and_not_proven() {
    let p = plus(P(9, "community", 0x19, Some(255)));
    let s = step(Some(p.clone()));
    assert_eq!((s.state, s.result.as_str()), (NotCovered, "3 of 4 in the release"));
    let row = rows(p).into_iter().find(|r| r.pid == 9).unwrap();
    assert_eq!((row.state, row.word), (NotCovered, "Signature only"));
}

#[test]
fn a_program_a_person_let_in_is_named_and_is_not_in_the_release() {
    for slot in [1, 3, 254] {
        let p = plus(P(9, "tool", 0x19, Some(slot)));
        let s = step(Some(p.clone()));
        assert_eq!((s.state, s.result.as_str()), (NotCovered, "3 of 4 in the release"));
        let row = rows(p).into_iter().find(|r| r.pid == 9).unwrap();
        assert_eq!((row.state, row.word), (NotCovered, "Enrolled here"));
        assert_eq!(
            row.reason,
            "A person let this program in on this machine. It is not in the signed tree."
        );
    }
}

#[test]
fn a_program_that_holds_more_than_it_was_admitted_with_is_no_pass() {
    let with = |now: u64| {
        let mut p = programs(&CLEAN);
        p.listed[1].live.as_mut().unwrap().caps = now;
        p.census.grown = u32::from(grew(0x19, now));
        let row = rows(p.clone()).into_iter().find(|r| r.pid == 2).unwrap();
        (row.state, row.caps, row.admitted, step(Some(p)).state)
    };
    assert_eq!(with(0x39), (NotCovered, Some(0x39), Some(0x19), NotChecked));
    assert_eq!(with(0x09), (Proven, Some(0x09), Some(0x19), Proven), "it dropped one");
}

#[test]
fn a_linux_program_or_one_that_starts_keeps_the_line_open() {
    let s = step(Some(plus(P(9, "busybox", 0, None))));
    assert_eq!((s.state, s.result.as_str()), (NotCovered, "3 programs, and 1 Linux program"));
    let young = programs_aged(&[&CLEAN[..], &[P(9, "app", 0x19, None)]].concat(), 10);
    assert_eq!(step(Some(young)).state, NotChecked);
}

#[test]
fn a_list_that_is_missing_empty_or_full_proves_nothing() {
    assert_eq!(step(None).state, Unread);
    assert_eq!(step(Some(programs(&[]))).state, NotChecked);
    let full = step(Some(Programs { full: true, ..programs(&CLEAN) }));
    assert_eq!(full.state, Unread);
    assert!(full.reason.contains("more programs may run"));
}

#[test]
fn each_row_says_what_it_stands_on() {
    let all = rows(programs(&CLEAN));
    let said: Vec<_> = all.iter().map(|r| (r.pid, r.name.as_str(), r.state, r.word)).collect();
    assert_eq!(
        said,
        [
            (0, "firmware tables", Stated, "Measured"),
            (1, "init", NotCovered, "In the kernel"),
            (2, "vfs", Proven, "In the release"),
            (3, "net.anon", Proven, "In the release"),
            (4, "net.nym", Proven, "In the release"),
        ]
    );
}

#[test]
fn an_entry_whose_program_left_is_not_proven_and_an_empty_name_shows_the_pid() {
    let mut p = programs(&CLEAN);
    p.listed[1].live = None;
    p.listed[2].live = Some(Named { name: Vec::new(), started_ms: None, caps: 0x1D });
    let all = rows(p);
    let gone = all.iter().find(|r| r.pid == 2).unwrap();
    assert_eq!((gone.state, gone.word), (NotCovered, "Not running"));
    let bare = all.iter().find(|r| r.pid == 3).unwrap();
    assert_eq!((bare.name.as_str(), &bare.started), ("pid 3", &None));
}

#[test]
fn a_start_time_reads_in_the_units_of_its_size() {
    let said = [0, 59_999, 60_000, 3_599_999, 3_600_000, 90_061_000].map(after_boot);
    let want = ["0 s", "59 s", "1 min 0 s", "59 min 59 s", "1 h 0 min", "25 h 1 min"];
    assert_eq!(said, want.map(|w| format!("{w} after boot")));
}
