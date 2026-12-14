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

//! Enter on an app built on this machine starts it through the Terminal:
//! only a `community.` listing this machine vouched for with every gate
//! passed, by the name after the prefix, and only the Terminal answer to
//! the request awaited is read.

use nonos_market_proto::{BondCode, Readiness};
use nonos_terminal_start::{answer, refused, Reply, Status};

use super::fixture::listing;
use crate::store::listing::Listing;
use crate::store::local_start::{heard, local, said, silent, Local, Pending, ANSWER_MS};
use crate::store::local_start::{NO_TERMINAL, SILENT, WAITING};

fn shown(id: &[u8], vouched: bool, ready: Option<bool>) -> Listing {
    let mut l = listing(id, b"App");
    l.known.vouched = vouched;
    l.known.readiness =
        ready.map(|r| Readiness { install_ready: r, gates: [r; 11], bond: BondCode::NotNeeded });
    l
}

#[test]
fn a_vouched_ready_app_built_here_starts_by_the_name_in_its_id() {
    let l = shown(b"community.hello-2", true, Some(true));
    assert_eq!(local(&l), Local::Start(b"hello-2"));
}

#[test]
fn an_app_not_vouched_for_or_not_ready_does_not_start() {
    assert_eq!(local(&shown(b"community.hello", false, Some(true))), Local::Other);
    assert_eq!(local(&shown(b"community.hello", true, Some(false))), Local::NotReady);
    assert_eq!(local(&shown(b"community.hello", true, None)), Local::NotReady, "unasked");
}

#[test]
fn every_other_listing_keeps_what_enter_did() {
    for id in [&b"linux.hello"[..], b"nonos.hello", b"hello", b"community."] {
        assert_eq!(local(&shown(id, true, Some(true))), Local::Other, "{id:?}");
    }
    // The crate name rule: one lower case word, never a path.
    for id in [&b"community.Hello"[..], b"community.a/b", b"community.../x", b"community.a b"] {
        assert_eq!(local(&shown(id, true, Some(true))), Local::Other, "{id:?}");
    }
    let long = [&b"community."[..], &[b'a'; 33][..]].concat();
    assert_eq!(local(&shown(&long, true, Some(true))), Local::Other, "past NAME_MAX");
}

#[test]
fn only_the_answer_to_the_request_awaited_is_read() {
    let p = Pending { seq: 7, terminal: 40, sent_ms: 0 };
    let started = answer(7, Status::Started);
    assert_eq!(heard(Some(p), 40, &started), Some(Reply::Started(0)));
    assert_eq!(heard(Some(p), 41, &started), None, "a stray sender");
    assert_eq!(heard(Some(p), 40, &answer(8, Status::Started)), None, "another seq");
    assert_eq!(heard(None, 40, &started), None, "nothing awaited");
    assert_eq!(heard(Some(p), 40, &started[..11]), None, "cut short");
    assert_eq!(heard(Some(p), 40, b"stray frame"), None);
    let busy = Some(Reply::Started(Status::Busy as i32));
    assert_eq!(heard(Some(p), 40, &answer(7, Status::Busy)), busy);
    let no = refused(7, "The package is not the one the release names.");
    let said = &b"The package is not the one the release names."[..];
    assert_eq!(heard(Some(p), 40, &no), Some(Reply::Refused(said)));
    assert_eq!(heard(Some(p), 41, &no), None, "a refusal from a stray sender");
}

#[test]
fn each_answer_reads_as_its_own_sentence() {
    let all = [Status::Started, Status::NotInstalled, Status::Busy, Status::Invalid];
    let words: Vec<&str> =
        all.iter().map(|s| core::str::from_utf8(said(*s as i32)).unwrap()).collect();
    assert_eq!(words[0], "started in a Terminal tab");
    assert!(words[1].contains("not built on this machine") && words[1].contains("nonos dev build"));
    assert!(words[2].contains("every Terminal tab is busy"));
    assert!(words[3].contains("refused the name"));
    let other = core::str::from_utf8(said(-5)).unwrap();
    let mut each: Vec<&str> = words.iter().copied().chain([other]).collect();
    each.extend([WAITING, NO_TERMINAL].map(|b| core::str::from_utf8(b).unwrap()));
    for s in &each {
        assert!(s.len() <= 60 && !s.contains('\''), "{s:?}");
    }
    each.sort_unstable();
    each.dedup();
    assert_eq!(each.len(), 7, "no two answers read alike");
}

#[test]
fn a_start_unanswered_for_ten_seconds_is_given_up_and_said() {
    let p = Some(Pending { seq: 7, terminal: 40, sent_ms: 1_000 });
    assert!(!silent(p, 1_000));
    assert!(!silent(p, 1_000 + ANSWER_MS - 1));
    assert!(silent(p, 1_000 + ANSWER_MS));
    assert!(!silent(None, u64::MAX), "nothing awaited is never silent");
    assert!(!silent(p, 0), "a clock behind the send is not past the time");
    assert_eq!(SILENT, b"the Terminal did not answer: press Enter to ask again");
}
