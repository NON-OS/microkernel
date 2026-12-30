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

//! Setup's choice refuses software installed here: the window stops on it
//! and says in plain words where setup asks again, on a start that keeps
//! nothing, or where Settings asks it to, on one that keeps its answers. Only
//! setup changes the choice, and only at a start, so the window asks the
//! kernel again only when the person says so.

use crate::model::says::{NOT_ALLOWED, NOT_ALLOWED_KEPT};
use crate::model::screen::{screen, Screen};
use crate::model::start::{Phase, Start, EACCES, EVERY_MS};
use crate::start_tests::launch_at;

#[test]
fn on_a_start_that_keeps_nothing_it_says_setup_asks_again_and_how() {
    let mut s = Start::new();
    launch_at(&mut s, 0, EACCES);
    assert_eq!(s.phase, Phase::Stopped(NOT_ALLOWED));
    assert_eq!(screen(Some(&s)), Screen::Stopped(NOT_ALLOWED));
    assert!(!s.installing, "nothing is being installed");
    for said in ["Setup asks again at the next start", "Also software installed here"] {
        assert!(NOT_ALLOWED.contains(said), "{said}: {NOT_ALLOWED}");
    }
}

#[test]
fn on_a_computer_that_keeps_setups_answers_it_says_where_settings_asks_setup_again() {
    let mut s = Start::new();
    s.keeps = true;
    launch_at(&mut s, 0, EACCES);
    assert_eq!(s.phase, Phase::Stopped(NOT_ALLOWED_KEPT));
    let row = "Ask about installed software at the next start";
    for said in ["Settings, then Security", row, "Also software installed here"] {
        assert!(NOT_ALLOWED_KEPT.contains(said), "{said}: {NOT_ALLOWED_KEPT}");
    }
    let security = include_str!("../../capsule_settings/src/settings/schema/blocks/security.rs");
    assert!(security.contains(&format!("\"{row}\"")), "the row is where the window says");
    assert!(!NOT_ALLOWED_KEPT.contains("Setup asks again at the next start"));
}

#[test]
fn it_asks_the_kernel_again_only_on_the_persons_word() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, EACCES);
    for now in (at + EVERY_MS..at + 3_600_000).step_by(EVERY_MS as usize) {
        assert!(s.tick(now).launch.is_none(), "no try of its own at {now}");
    }
    assert_eq!(s.again_in(at + 3_600_000), None, "no countdown is shown");
    assert!(s.restart(), "Try again");
    let (_, again) = launch_at(&mut s, at + 3_600_000, EACCES);
    assert!(again - at - 3_600_000 <= EVERY_MS, "asked at once");
    assert_eq!(s.phase, Phase::Stopped(NOT_ALLOWED));
}

/// Each wait says what it waits for and how long it may take, and each
/// failure is one sentence with what to do.
#[test]
fn each_wait_says_how_long_and_each_failure_what_to_do() {
    use crate::model::route::NO_ROUTE;
    use crate::model::says::{
        no_room, refused, CONNECTING, NOT_A_LINK, NOT_SET_UP, NO_ROOM, SETTING_UP_NOTE,
        STARTING_NOTE,
    };
    for (wait, how_long) in [
        (SETTING_UP_NOTE, "fifteen"),
        (STARTING_NOTE, "ten minutes"),
        (CONNECTING, "a few minutes"),
        (NO_ROUTE, "a few minutes"),
    ] {
        assert!(wait.contains(how_long), "{wait}");
    }
    for (failure, what_to_do) in [
        (NOT_A_LINK, "paste the whole link"),
        (NOT_SET_UP, "Press Ctrl+R"),
        (NO_ROOM, "delete files or chats"),
        (NO_ROUTE, "check the network in Settings"),
        (NOT_ALLOWED, "choose \"Also software installed here\""),
    ] {
        assert!(failure.contains(what_to_do), "{failure}");
    }
    let said = refused("errorAgent CMD PROHIBITED");
    assert!(
        said.contains("(errorAgent CMD PROHIBITED)") && said.contains("close and open SimpleX"),
        "{said}"
    );
    for full in [
        "errorStore SQLiteFull",
        "errorDatabase full",
        "errorChat ENOSPC",
        "errorAgent INTERNAL noSpace",
    ] {
        assert!(no_room(full), "{full}");
    }
    for other in
        ["errorAgent BROKER NETWORK", "error invalidServer", "errorStore userNotFound", "fully"]
    {
        assert!(!no_room(other), "{other}");
    }
}

/// An error that names a full store says the computer has no room, and
/// another names itself in a sentence that says what to do.
#[test]
fn a_full_store_is_said_as_no_room_and_another_error_as_what_to_do() {
    use crate::fixture::{event, ready};
    use crate::model::says::NO_ROOM;
    let mut m = ready();
    m.apply(event(r#"{"type":"chatCmdError","chatError":{"type":"errorStore","storeError":{"type":"databaseFull"}}}"#));
    assert_eq!(m.notice, NO_ROOM);
    m.apply(event(
        r#"{"type":"chatCmdError","chatError":{"type":"error","errorType":{"type":"prohibited"}}}"#,
    ));
    assert!(m.notice.starts_with("SimpleX could not do that (error prohibited)"), "{}", m.notice);
}

/// What the pinned core answers when the volume under its home is full
/// (its home on a full volume of 4 MiB, the core run on the host with the
/// Debian packages it pins): a store error whose message is SQLite's commit
/// after it rolled the transaction back by itself. The window says it in
/// its own words, the message never.
#[test]
fn the_cores_answer_on_a_full_volume_is_said_as_no_room() {
    use crate::fixture::{event, ready};
    use crate::model::says::NO_ROOM;
    const FULL: &str = r#"{"type":"chatCmdError","chatError":{"type":"errorStore","storeError":{"type":"dBException","message":"SQLite3 returned ErrorError while attempting to perform step: cannot commit - no transaction is active"}}}"#;
    let mut m = ready();
    m.apply(event(FULL));
    assert_eq!(m.notice, NO_ROOM);
    assert!(NO_ROOM.contains("most likely") && NO_ROOM.contains("delete files or chats"));
    let disk = FULL.replace("cannot commit - no transaction is active", "database or disk is full");
    m.apply(event(&disk));
    assert_eq!(m.notice, NO_ROOM, "SQLite's own words for it");
    let other = FULL.replace(
        "cannot commit - no transaction is active",
        "UNIQUE constraint failed: users.name",
    );
    m.apply(event(&other));
    assert!(
        m.notice.starts_with("SimpleX could not do that (errorStore dBException)"),
        "{}",
        m.notice
    );
    assert!(
        !m.notice.contains("UNIQUE") && !m.notice.contains("users.name"),
        "the message is never shown"
    );
}

/// The starting pane shows on every start, the first and each one after, so
/// its note says the long wait belongs to a first start only.
#[test]
fn the_starting_note_holds_for_a_later_start_too() {
    use crate::model::says::STARTING_NOTE;
    assert!(!STARTING_NOTE.starts_with("The first start"), "{STARTING_NOTE}");
    assert!(STARTING_NOTE.contains("a later start"), "{STARTING_NOTE}");
}
