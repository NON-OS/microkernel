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

//! A keep ask: Files keeps the file the asker saved only once the person
//! says yes in Files, says to the asker how it went, and keeps nothing on
//! a no, a full disk or a start that keeps nothing.

use super::store::Folders;
use crate::*;

const EDITOR: u32 = 40;
const NOTES: &str = "/home/nonos/notes.txt";

fn front(group: u32) -> Sender<'static> {
    Sender { group, in_front: true, name: "text_editor" }
}

fn call(d: &mut Desk, s: &mut Folders, from: Sender, op: u8, body: &[u8]) -> (u8, Vec<u8>) {
    let r = d.call(&from, &pick_frame(op, 0, body).unwrap(), 0, s);
    let f = pick_decode(&r).unwrap();
    assert_eq!(f.op, op);
    (f.status, f.body.to_vec())
}

fn saved() -> Folders {
    let mut s = Folders::default();
    s.files.insert(NOTES.into(), b"remember the backup".to_vec());
    s
}

fn asked(s: &mut Folders) -> Desk {
    let mut d = Desk::new();
    let body = ask_keep_body(NOTES).unwrap();
    assert_eq!(call(&mut d, s, front(EDITOR), ASK_KEEP, &body).0, P_OK);
    d
}

#[test]
fn a_keep_is_kept_only_once_the_person_says_yes_and_the_asker_hears_it() {
    let mut s = saved();
    let mut d = asked(&mut s);
    let shown = d.showing().unwrap();
    assert_eq!((shown.who, shown.want), ("text_editor", &Want::Keep { path: NOTES.into() }));
    assert_eq!(call(&mut d, &mut s, front(EDITOR), STATE, &[]), (P_OK, vec![WAITING]));
    assert!(s.kept.is_empty(), "nothing is kept while the person has not said");
    assert_eq!(d.choose_keep(&mut s), P_OK);
    assert_eq!(s.kept.get(NOTES).map(Vec::as_slice), Some(&b"remember the backup"[..]));
    let (st, body) = call(&mut d, &mut s, front(EDITOR), STATE, &[]);
    assert_eq!((st, kept_of(&body)), (P_OK, true));
    assert_eq!(d.owner(), None, "the answer ends the pick");
}

#[test]
fn a_no_keeps_nothing_and_the_asker_hears_no() {
    let mut s = saved();
    let mut d = asked(&mut s);
    d.refuse();
    assert_eq!(call(&mut d, &mut s, front(EDITOR), STATE, &[]).0, E_REFUSED);
    assert!(s.kept.is_empty());
    assert_eq!(d.choose_keep(&mut s), E_NOPICK, "no yes after the pick is gone");
}

#[test]
fn a_full_disk_or_a_start_that_keeps_nothing_is_said_and_keeps_the_copy_before() {
    for refused in [E_FULL, E_SHUT] {
        let mut s = saved();
        s.kept.insert(NOTES.into(), b"older".to_vec());
        s.keep_refused = Some(refused);
        let mut d = asked(&mut s);
        assert_eq!(d.choose_keep(&mut s), refused);
        assert_eq!(call(&mut d, &mut s, front(EDITOR), STATE, &[]), (refused, vec![]));
        assert_eq!(s.kept.get(NOTES).map(Vec::as_slice), Some(&b"older"[..]));
    }
    assert!(
        says(E_FULL).contains("room for kept files") && says(E_SHUT).contains("nothing is kept")
    );
    // The room for kept files is a fixed part of the disk: a full one is not
    // a full disk, however much the disk has free.
    assert!(!says(E_FULL).contains("disk is full"));
}

#[test]
fn only_the_window_in_front_asks_and_only_the_asker_hears() {
    let mut s = saved();
    let mut d = Desk::new();
    let body = ask_keep_body(NOTES).unwrap();
    let behind = Sender { group: EDITOR, in_front: false, name: "text_editor" };
    assert_eq!(call(&mut d, &mut s, behind, ASK_KEEP, &body).0, E_UNSEEN);
    let mut d = asked(&mut s);
    assert_eq!(call(&mut d, &mut s, front(77), STATE, &[]).0, E_NOPICK);
    assert_eq!(call(&mut d, &mut s, front(77), ASK_KEEP, &body).0, E_BUSY);
}

#[test]
fn every_op_the_desk_refuses_to_a_window_behind_is_an_ask() {
    let mut s = saved();
    let behind = Sender { group: EDITOR, in_front: false, name: "text_editor" };
    for op in 1..=LAST_OP {
        let refused = call(&mut Desk::new(), &mut s, behind, op, &[]).0 == E_UNSEEN;
        assert_eq!(is_ask(&pick_frame(op, 0, &[]).unwrap()), refused, "op {op}");
    }
    assert!(is_ask(&pick_frame(ASK_KEEP, 0, &ask_keep_body(NOTES).unwrap()).unwrap()));
    assert!(!is_ask(b"NPK"), "too short to say");
}

#[test]
fn a_keep_names_one_whole_plain_path() {
    for good in [NOTES, "/a", "/home/nonos/trip/day 1.txt"] {
        assert_eq!(ask_keep_of(&ask_keep_body(good).unwrap()), Some(good), "{good:?}");
    }
    let long = format!("/{}", "x".repeat(NAME_MAX));
    for bad in [
        "",
        "/",
        "notes.txt",
        "/home/../etc/passwd",
        "/home/./notes",
        "/home//notes",
        "/home/nonos/",
        "/home/.hidden/notes",
        "/home/n\u{e9}e.txt",
        "/home/a\tb",
        long.as_str(),
    ] {
        assert_eq!(kept_path(bad.as_bytes()), None, "{bad:?}");
        let mut s = saved();
        let mut d = Desk::new();
        let st = call(&mut d, &mut s, front(EDITOR), ASK_KEEP, bad.as_bytes()).0;
        assert_eq!(st, E_NAME, "{bad:?}");
    }
    assert!(pick_decode(&pick_frame(ASK_KEEP, 0, NOTES.as_bytes()).unwrap()).is_some());
}
