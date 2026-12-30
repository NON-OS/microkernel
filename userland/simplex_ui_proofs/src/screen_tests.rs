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

//! What the window says about the core: installing while every launch so far
//! answered busy before any run, starting once a run is going, stopped with
//! why, and started again on the person's word; and no route to the relays,
//! said while the core reports relays it cannot reach and ended by anything
//! that crossed a relay since.

use crate::fixture::ready;
use crate::model::route::{no_route, NO_ROUTE};
use crate::model::says::NOT_SET_UP;
use crate::model::screen::{screen, Screen, INSTALL_MS};
use crate::model::start::{Phase, Start, EBUSY, EVERY_MS};
use crate::proto::envelope::Incoming;
use crate::proto::resp::Resp;
use crate::start_tests::launch_at;

#[test]
fn an_install_past_its_bound_is_said_to_be_still_not_set_up_and_no_more() {
    let mut s = Start::new();
    let (_, first) = launch_at(&mut s, 0, EBUSY);
    let mut at = first;
    while at < first + INSTALL_MS - EVERY_MS {
        (_, at) = launch_at(&mut s, at + EVERY_MS, EBUSY);
        assert_eq!(screen(Some(&s)), Screen::Installing, "within the bound, at {at} ms");
    }
    while at < first + INSTALL_MS + EVERY_MS {
        (_, at) = launch_at(&mut s, at + EVERY_MS, EBUSY);
    }
    assert_eq!(screen(Some(&s)), Screen::InstallingLong, "counted from the first busy answer");
    launch_at(&mut s, at + EVERY_MS, 0);
    assert_eq!(screen(Some(&s)), Screen::Starting, "placed at last, it starts");
}

#[test]
fn the_words_past_the_bound_claim_only_the_time_and_the_tries() {
    use crate::model::says::{SETTING_UP_LONG, SETTING_UP_LONG_NOTE, SETTING_UP_NOTE};
    assert!(SETTING_UP_NOTE.contains("fifteen") && INSTALL_MS > 15 * 60_000);
    assert!(SETTING_UP_LONG_NOTE.contains("twenty minutes") && INSTALL_MS == 20 * 60_000);
    assert!(!SETTING_UP_LONG.contains("being set up"));
    let paint = include_str!("../../capsule_simplex_ui/src/ui/paint_core.rs");
    assert!(
        paint.contains("Screen::InstallingLong => (SETTING_UP_LONG, SETTING_UP_LONG_NOTE, \"\"),")
    );
}

#[test]
fn busy_answers_before_any_run_are_the_install_and_a_run_is_the_start() {
    let mut s = Start::new();
    assert_eq!(screen(Some(&s)), Screen::Starting, "nothing asked yet");
    let (_, at) = launch_at(&mut s, 0, EBUSY);
    assert_eq!(screen(Some(&s)), Screen::Installing);
    let (_, at) = launch_at(&mut s, at + EVERY_MS, EBUSY);
    assert_eq!(screen(Some(&s)), Screen::Installing, "still placing it");
    launch_at(&mut s, at + EVERY_MS, 0);
    assert_eq!(screen(Some(&s)), Screen::Starting, "placed and running");
    s.found();
    assert_eq!(screen(Some(&s)), Screen::Chats);
}

#[test]
fn a_stopped_core_says_why_and_starts_again_on_the_word() {
    let mut s = Start::new();
    let (_, at) = launch_at(&mut s, 0, -1);
    let Phase::Stopped(why) = s.phase else { panic!("{:?}", s.phase) };
    assert_eq!(why, NOT_SET_UP, "a refused launch says so, never a blank pane");
    assert_eq!(screen(Some(&s)), Screen::Stopped(why));
    assert!(s.restart());
    assert_eq!(s.phase, Phase::Launch(None));
    let step = s.tick(at);
    assert_eq!(step.launch, Some(None), "launched at once, not a tick later");
    assert!(!s.restart(), "only a stopped core is started again");
}

#[test]
fn a_relay_not_reached_is_no_route() {
    for words in
        ["errorAgent BROKER NETWORK", "errorAgent BROKER TIMEOUT", "errorAgent BROKER HOST"]
    {
        assert!(no_route(words), "{words}");
    }
    for words in ["errorAgent BROKER RESPONSE", "errorStore userContactLinkNotFound", "errorAgent"]
    {
        assert!(!no_route(words), "{words}");
    }
}

#[test]
fn no_route_is_said_and_ended_by_what_crosses_a_relay() {
    let mut m = ready();
    let err = Resp::Error("errorAgent BROKER NETWORK".into());
    assert!(m.apply(Incoming { corr: None, resp: err }));
    assert!(m.route_down);
    assert_eq!(m.notice, NO_ROUTE);
    assert!(m.apply(Incoming { corr: None, resp: Resp::Chats(vec![]) }));
    assert!(m.route_down, "the chat list is the core's own; it crossed no relay");
    assert!(m.apply(Incoming { corr: None, resp: Resp::Connecting }));
    assert!(!m.route_down);
    assert_ne!(m.notice, NO_ROUTE);
}
