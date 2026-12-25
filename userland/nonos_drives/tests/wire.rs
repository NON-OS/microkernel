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

//! The drive service's wire: the card Files is sent says what the watch
//! holds, Eject over the wire ejects, a message that does not parse is
//! refused, and a reply cut short or padded does not parse.

#[path = "common/fake.rs"]
mod fake;
#[path = "common/images.rs"]
mod images;

use fake::FakeStick;
use images::image;
use nonos_drives::wire::{
    card, read_reply, reply, request, serve, Card, Kind, EBADMSG, EINVAL, NOTE_MAX, OP_EJECT,
    OP_STATUS, REPLY_MAX,
};
use nonos_drives::words::NOT_OPENABLE;
use nonos_drives::Watch;

fn ask(w: &mut Watch, s: &mut FakeStick, op: u16) -> Card {
    let answer = serve(w, s, &request(op, 7));
    assert!(answer.len() <= REPLY_MAX);
    let (got_op, id, card) = read_reply(&answer).expect("parses");
    assert_eq!((got_op, id), (op, 7));
    card.expect("status 0")
}

#[test]
fn with_no_stick_there_is_no_card() {
    let mut s = FakeStick::new(image("fat32"));
    s.present = false;
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    let c = ask(&mut w, &mut s, OP_STATUS);
    assert_eq!(c.kind, Kind::None);
    assert!(!c.can_eject);
}

#[test]
fn a_stick_is_sent_with_its_name_size_and_eject() {
    let mut s = FakeStick::new(image("exfat"));
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    let c = ask(&mut w, &mut s, OP_STATUS);
    assert_eq!((c.kind, c.can_eject), (Kind::Drive, true));
    assert_eq!(c.title, "NONOSX");
    assert!(c.detail.ends_with(" · exFAT"), "{}", c.detail);
    assert_eq!(c.note, "");
    let c = ask(&mut w, &mut s, OP_EJECT);
    assert_eq!(c.note, "Safe to remove NONOSX");
    assert!(!c.can_eject, "an ejected stick offers no second Eject");
    s.swap(image("fat12"));
    w.tick(500, &mut s);
    let c = ask(&mut w, &mut s, OP_STATUS);
    assert_eq!((c.title.as_str(), c.can_eject), ("NONOS12", true), "another stick in its place");
}

#[test]
fn without_the_read_grant_the_card_says_so_and_offers_nothing() {
    let mut s = FakeStick::new(image("fat32"));
    s.may_read = false;
    let mut w = Watch::new(false);
    w.tick(0, &mut s);
    let c = ask(&mut w, &mut s, OP_STATUS);
    assert_eq!((c.kind, c.can_eject), (Kind::NotOpenable, false));
    assert_eq!(c.note, NOT_OPENABLE);
    let c = ask(&mut w, &mut s, OP_EJECT);
    assert_eq!(c.note, NOT_OPENABLE);
    assert_eq!((s.reads, s.writes, s.flushes), (0, 0, 0), "and does nothing else");
}

#[test]
fn a_message_that_does_not_parse_is_refused() {
    let mut s = FakeStick::new(image("fat16"));
    let mut w = Watch::new(true);
    let status = |r: Vec<u8>| match read_reply(&r) {
        Some((_, _, Err(e))) => e,
        other => panic!("{other:?}"),
    };
    assert_eq!(status(serve(&mut w, &mut s, b"short")), EBADMSG);
    let mut bad = request(OP_STATUS, 1);
    bad[0] ^= 1;
    assert_eq!(status(serve(&mut w, &mut s, &bad)), EBADMSG);
    let mut long = request(OP_STATUS, 1);
    long.push(0);
    assert_eq!(status(serve(&mut w, &mut s, &long)), EBADMSG, "a body longer than its header says");
    assert_eq!(status(serve(&mut w, &mut s, &request(9, 1))), EINVAL);
}

#[test]
fn a_reply_cut_short_padded_or_overlong_does_not_parse() {
    let c = Card {
        kind: Kind::Drive,
        can_eject: true,
        title: "Holiday".into(),
        detail: "16 GB · FAT32".into(),
        note: "x".repeat(NOTE_MAX + 40),
    };
    let r = reply(OP_STATUS, 3, 0, Some(&c));
    let (_, _, got) = read_reply(&r).unwrap();
    let got = got.unwrap();
    assert_eq!(got.note.len(), NOTE_MAX, "a long line is cut to its most");
    for n in 0..r.len() {
        assert!(read_reply(&r[..n]).is_none(), "cut to {n}");
    }
    let mut padded = r.clone();
    padded.push(0);
    assert!(read_reply(&padded).is_none());
}

#[test]
fn a_line_is_cut_at_a_character_never_inside_one() {
    let c = Card {
        kind: Kind::Drive,
        can_eject: false,
        title: "é".repeat(40),
        detail: String::new(),
        note: String::new(),
    };
    let (_, _, got) = read_reply(&reply(OP_STATUS, 1, 0, Some(&c))).unwrap();
    assert_eq!(got.unwrap().title, "é".repeat(32));
}

#[test]
fn the_card_for_each_shown_state_matches_what_serve_sends() {
    let mut s = FakeStick::new(vec![0u8; 4096 * 512]);
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    let c = ask(&mut w, &mut s, OP_STATUS);
    assert_eq!(c, card(w.shown()));
    assert_eq!(c.title, "USB drive");
}
