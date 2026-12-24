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

//! An open vfs refuses without saying the file is absent never finishes the
//! restore: the record is asked for again, as for a late answer, and the
//! kept settings go on waiting. Before, every failed open was taken for an
//! absent file, so a vfs out of handles, or still loading, finished the
//! restore with defaults, network and privacy settings among them.

use crate::restore::stage::{got_of, next, Failed, Got, Stage};

const ASK: &str = include_str!("../../capsule_policy/src/restore/tick/ask.rs");

#[test]
fn a_refused_record_is_asked_again_however_long_it_takes() {
    for stage in [Stage::Marker, Stage::Answers, Stage::Values] {
        let mut now = stage;
        for _ in 0..10_000 {
            now = next(now, got_of(Failed::Refused));
        }
        assert_eq!(now, stage, "{stage:?} never finished on a refusal");
    }
}

#[test]
fn only_an_absent_record_moves_the_restore_on() {
    assert_eq!(got_of(Failed::Absent), Got::No);
    assert_eq!(next(Stage::Marker, got_of(Failed::Absent)), Stage::Finished, "nothing was kept");
    assert_eq!(got_of(Failed::Late), Got::Late);
    assert_eq!(got_of(Failed::Refused), Got::Late);
}

#[test]
fn the_reader_says_refused_for_every_failure_but_absent() {
    let map = ASK.find("read_file_why(").expect("the read");
    let tail = &ASK[map..];
    let absent = tail.find("=> Failed::Absent").expect("absent");
    assert!(tail[..absent].contains("ReadFailed::Absent"), "absent is vfs's own absent");
    assert!(!tail[..absent].contains("Refused(_)"), "a refusal is never absent");
    let refused = tail.find("=> Failed::Refused").expect("refused");
    assert!(tail[absent..refused].contains("ReadFailed::Refused(_)"));
    assert!(tail[absent..refused].contains("ReadFailed::Unread(_)"));
}
