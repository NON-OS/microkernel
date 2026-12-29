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

//! A pick, end to end, and each way a process other than the asker, or the
//! asker itself, could make it go where it should not.

use super::store::Folders;
use crate::*;

const A: u32 = 40;
const B: u32 = 77;

fn front(group: u32) -> Sender<'static> {
    Sender { group, in_front: true, name: "simplex_ui" }
}

fn behind(group: u32) -> Sender<'static> {
    Sender { group, in_front: false, name: "other" }
}

/// The status and body of the reply to `op` with `body` from `from`.
fn call(
    d: &mut Desk,
    s: &mut Folders,
    from: Sender,
    op: u8,
    body: &[u8],
    now: u64,
) -> (u8, Vec<u8>) {
    let r = d.call(&from, &pick_frame(op, 0, body).unwrap(), now, s);
    let f = pick_decode(&r).unwrap();
    assert_eq!(f.op, op);
    (f.status, f.body.to_vec())
}

fn with_file(path: &str, bytes: &[u8]) -> Folders {
    let mut s = Folders::default();
    s.files.insert(path.into(), bytes.to_vec());
    s
}

#[test]
fn an_open_tells_the_asker_the_plain_name_and_size_and_ends_with_its_last_byte() {
    let mut s = with_file("/root/home/trip/notes.txt", b"hello world");
    let mut d = Desk::new();
    assert_eq!(call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(1 << 20), 0).0, P_OK);
    let shown = d.showing().unwrap();
    assert_eq!((shown.who, shown.want), ("simplex_ui", &Want::Open { max: 1 << 20 }));
    assert_eq!(call(&mut d, &mut s, front(A), STATE, &[], 1), (P_OK, vec![WAITING]));
    assert_eq!(d.choose_open("/root/home/trip/notes.txt", 11), Chose::Done);
    assert_eq!(d.showing(), None);
    let (st, body) = call(&mut d, &mut s, front(A), STATE, &[], 2);
    assert_eq!((st, state_of(&body)), (P_OK, Some(Some((11, "notes.txt")))));
    assert!(!String::from_utf8_lossy(&body).contains("trip"), "never the folder");
    assert_eq!(
        call(&mut d, &mut s, front(A), READ, &read_body(0, 6), 3),
        (P_OK, b"hello ".to_vec())
    );
    assert_eq!(
        call(&mut d, &mut s, front(A), READ, &read_body(6, 100), 4),
        (P_OK, b"world".to_vec())
    );
    assert_eq!(d.owner(), None, "the last byte ends the pick");
    assert_eq!(call(&mut d, &mut s, front(A), READ, &read_body(11, 1), 5).0, E_NOPICK);
}

#[test]
fn another_process_cannot_take_over_a_pick_or_open_a_second() {
    let mut s = with_file("/root/home/a.txt", b"secret");
    let mut d = Desk::new();
    call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(100), 0);
    for op in [STATE, READ, WRITE, END] {
        let body = match op {
            READ => read_body(0, 6),
            WRITE => write_body(0, b"x").unwrap(),
            _ => vec![],
        };
        assert_eq!(call(&mut d, &mut s, front(B), op, &body, 1).0, E_NOPICK, "op {op}");
    }
    assert_eq!(call(&mut d, &mut s, front(B), ASK_OPEN, &ask_open_body(9), 1).0, E_BUSY);
    assert_eq!(
        call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(9), 1).0,
        E_BUSY,
        "one at a time"
    );
    assert_eq!(d.choose_open("/root/home/a.txt", 6), Chose::Done);
    assert_eq!(call(&mut d, &mut s, front(B), READ, &read_body(0, 6), 2).0, E_NOPICK);
    assert_eq!(call(&mut d, &mut s, front(B), END, &[], 2).0, E_NOPICK);
    assert_eq!(
        call(&mut d, &mut s, front(A), READ, &read_body(0, 6), 3),
        (P_OK, b"secret".to_vec())
    );
}

#[test]
fn only_the_window_in_front_may_ask() {
    let mut s = Folders::default();
    let mut d = Desk::new();
    assert_eq!(call(&mut d, &mut s, behind(B), ASK_OPEN, &ask_open_body(9), 0).0, E_UNSEEN);
    assert_eq!(
        call(&mut d, &mut s, behind(B), ASK_SAVE, &ask_save_body(3, "a").unwrap(), 0).0,
        E_UNSEEN
    );
    assert_eq!(d.owner(), None);
}

#[test]
fn a_pick_with_no_choice_made_gives_no_bytes_and_a_refusal_is_told_once() {
    let mut s = with_file("/root/home/a.txt", b"abc");
    let mut d = Desk::new();
    call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(9), 0);
    assert_eq!(call(&mut d, &mut s, front(A), READ, &read_body(0, 3), 1).0, E_NOT_YET);
    d.refuse();
    assert_eq!(d.showing(), None);
    assert_eq!(d.choose_open("/root/home/a.txt", 3), Chose::Not(E_NOPICK), "refused stays refused");
    assert_eq!(call(&mut d, &mut s, front(A), STATE, &[], 2).0, E_REFUSED);
    assert_eq!(call(&mut d, &mut s, front(A), STATE, &[], 3).0, E_NOPICK);
}

#[test]
fn a_suggested_name_that_is_a_path_or_disguised_opens_no_pick() {
    let mut s = Folders::default();
    let mut d = Desk::new();
    for bad in ["../../root/.keys", "a/b", ".profile", "x\u{202e}txt.exe", "a\\b", ""] {
        let mut body = 4u64.to_le_bytes().to_vec();
        body.push(bad.len() as u8);
        body.extend_from_slice(bad.as_bytes());
        assert_eq!(call(&mut d, &mut s, front(A), ASK_SAVE, &body, 0).0, E_NAME, "{bad:?}");
        assert_eq!(d.owner(), None);
    }
    call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(2, "ok.txt").unwrap(), 0);
    assert_eq!(d.choose_save("/root/home/docs/", false, &mut s), Chose::Done);
    assert!(s.files.contains_key("/root/home/docs/.ok.txt.part"), "{:?}", s.files.keys());
}

#[test]
fn a_size_that_lies_is_refused_and_leaves_no_file() {
    let mut s = with_file("/root/home/big.bin", &[7; 50]);
    let mut d = Desk::new();
    call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(10), 0);
    assert_eq!(
        d.choose_open("/root/home/big.bin", 50),
        Chose::Not(E_SIZE),
        "bigger than the asker takes"
    );
    assert!(d.showing().is_some(), "the person may pick another");
    call(&mut d, &mut s, front(A), END, &[], 1);
    call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(4, "n.txt").unwrap(), 2);
    assert_eq!(d.choose_save("/root/home", false, &mut s), Chose::Done);
    assert_eq!(call(&mut d, &mut s, front(A), WRITE, &write_body(0, b"abc").unwrap(), 3).0, P_OK);
    assert_eq!(call(&mut d, &mut s, front(A), WRITE, &write_body(3, b"de").unwrap(), 4).0, E_SIZE);
    assert_eq!(d.owner(), None);
    assert!(
        !s.files.contains_key("/root/home/n.txt")
            && !s.files.contains_key("/root/home/.n.txt.part")
    );
    assert_eq!(
        call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(0, "z").unwrap(), 5).0,
        E_SIZE
    );
    assert_eq!(call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(0), 5).0, E_SIZE);
}

#[test]
fn a_piece_out_of_order_is_refused_and_the_pick_goes_on_in_order() {
    let mut s = with_file("/root/home/a.txt", b"abcdef");
    let mut d = Desk::new();
    call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(9), 0);
    d.choose_open("/root/home/a.txt", 6);
    assert_eq!(call(&mut d, &mut s, front(A), READ, &read_body(3, 3), 1).0, E_ORDER);
    assert_eq!(call(&mut d, &mut s, front(A), READ, &read_body(0, 3), 2), (P_OK, b"abc".to_vec()));
    assert_eq!(
        call(&mut d, &mut s, front(A), READ, &read_body(0, 3), 3).0,
        E_ORDER,
        "no read again"
    );
    call(&mut d, &mut s, front(A), END, &[], 4);
    call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(4, "w.txt").unwrap(), 5);
    d.choose_save("/root/home", false, &mut s);
    assert_eq!(call(&mut d, &mut s, front(A), WRITE, &write_body(2, b"cd").unwrap(), 6).0, E_ORDER);
    assert_eq!(
        call(&mut d, &mut s, front(A), WRITE, &write_body(0, b"ab").unwrap(), 7),
        (P_OK, written_body(2))
    );
    assert_eq!(
        call(&mut d, &mut s, front(A), WRITE, &write_body(2, b"cd").unwrap(), 8),
        (P_OK, written_body(4))
    );
    assert_eq!(s.files.get("/root/home/w.txt").map(Vec::as_slice), Some(&b"abcd"[..]));
    assert_eq!(d.owner(), None);
}

#[test]
fn a_save_writes_over_a_file_only_when_asked_and_only_when_whole() {
    let mut s = with_file("/root/home/r.txt", b"old");
    let mut d = Desk::new();
    call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(3, "r.txt").unwrap(), 0);
    assert_eq!(d.choose_save("/root/home", false, &mut s), Chose::AskFirst);
    assert_eq!(d.choose_save("/root/home", true, &mut s), Chose::Done);
    call(&mut d, &mut s, front(A), WRITE, &write_body(0, b"ne").unwrap(), 1);
    assert_eq!(s.files["/root/home/r.txt"], b"old", "not written over before the last byte");
    assert_eq!(call(&mut d, &mut s, front(A), END, &[], 2).0, P_OK, "cut short");
    assert_eq!(s.files["/root/home/r.txt"], b"old");
    assert_eq!(s.files.len(), 1, "the part is removed: {:?}", s.files.keys());
}

#[test]
fn a_pick_ends_when_the_asker_is_gone_or_silent() {
    let mut s = Folders::default();
    let mut d = Desk::new();
    call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(9, "p.txt").unwrap(), 0);
    d.choose_save("/root/home", false, &mut s);
    call(&mut d, &mut s, front(A), WRITE, &write_body(0, b"abc").unwrap(), 1_000);
    assert!(!d.tick(1_000 + IDLE_MS, true, &mut s), "still within IDLE_MS of its last call");
    assert!(d.tick(1_000 + IDLE_MS + 1, true, &mut s));
    assert!(s.files.is_empty(), "{:?}", s.files.keys());
    call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(9, "p.txt").unwrap(), 5_000);
    d.choose_save("/root/home", false, &mut s);
    assert!(d.tick(5_001, false, &mut s), "the asker is gone");
    assert!(s.files.is_empty() && d.owner().is_none());
    assert!(!d.tick(9_000, false, &mut s), "nothing open");
}

#[test]
fn a_store_that_fails_ends_the_pick_and_removes_the_part() {
    let mut s = Folders::default();
    let mut d = Desk::new();
    call(&mut d, &mut s, front(A), ASK_SAVE, &ask_save_body(4, "f.txt").unwrap(), 0);
    d.choose_save("/root/home", false, &mut s);
    s.fail_append = true;
    assert_eq!(call(&mut d, &mut s, front(A), WRITE, &write_body(0, b"ab").unwrap(), 1).0, E_IO);
    assert!(s.files.is_empty() && d.owner().is_none());
    let mut s = with_file("/root/home/g.txt", b"abcdef");
    call(&mut d, &mut s, front(A), ASK_OPEN, &ask_open_body(9), 2);
    d.choose_open("/root/home/g.txt", 6);
    s.files.clear();
    assert_eq!(
        call(&mut d, &mut s, front(A), READ, &read_body(0, 6), 3).0,
        E_IO,
        "the file went away"
    );
    assert_eq!(d.owner(), None);
}

#[test]
fn a_frame_that_is_not_a_request_gets_no_bytes() {
    let mut s = with_file("/root/home/a.txt", b"abc");
    let mut d = Desk::new();
    assert!(d.call(&front(A), b"hello", 0, &mut s).is_empty(), "not a pick frame: dropped");
    let mut f = pick_frame(ASK_OPEN, 0, &ask_open_body(9)).unwrap();
    f.push(1);
    assert_eq!(pick_decode(&d.call(&front(A), &f, 0, &mut s)).unwrap().status, E_LEN);
    let answered = pick_frame(ASK_OPEN, P_OK, &ask_open_body(9)).unwrap();
    let mut answered = answered;
    answered[5] = E_BUSY;
    assert_eq!(pick_decode(&d.call(&front(A), &answered, 0, &mut s)).unwrap().status, E_LEN);
    assert_eq!(d.owner(), None);
}
