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

//! Keeping the chats and the files folder's room, in the box wire's own
//! frames: the window asks where the chats stand when it starts, `/keep`
//! keeps them and the header says whether they are saved, `/forget` asks in
//! plain words and only Enter forgets, and `/room` says the room taken and
//! free. A refusal is said with the crate's own words.

use nonos_serve_wire::boxed::{
    box_decode, box_put, says, BOX_HEADER, E_BUSY, E_NOHOME, FILE_ROOM, KEEP, KEEP_FORGET, KEEP_ON,
    KEEP_SAVE, KEEP_STATE, KEPT_KEPT, KEPT_LIVE, SAVED_DONE, SAVED_NEAR_FULL, SAVED_NOT_YET,
    SAVED_UNFINISHED,
};

use crate::fixture::ready;
use crate::model::box_ask::{answer, BoxAsk};
use crate::model::focus::{Focus, Key};
use crate::model::home::word;
use crate::model::keep::{keep_word, room_words, FORGET_ASK};
use crate::model::state::Model;

fn reply(op: u8, status: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; BOX_HEADER + body.len()];
    let n = box_put(&mut out, op, status, body).unwrap();
    out.truncate(n);
    out
}

fn line(m: &mut Model, text: &str) {
    m.box_out.clear();
    (m.focus, m.compose) = (Focus::Compose, String::from(text));
    m.submit();
}

fn answered(m: &mut Model, ask: &BoxAsk, op: u8, status: u8, body: &[u8]) {
    let a = answer(ask, &reply(op, status, body)).unwrap();
    m.box_answered(ask, &a);
}

#[test]
fn the_calls_are_the_box_wires_own_frames() {
    let f = BoxAsk::Keep(KEEP_ON).frame().unwrap();
    let got = box_decode(&f).unwrap();
    assert_eq!((got.op, got.status, got.body), (KEEP, 0, &[KEEP_ON][..]));
    assert_eq!(&f[..4], b"NBX1");
    let f = BoxAsk::Room.frame().unwrap();
    let got = box_decode(&f).unwrap();
    assert_eq!((got.op, got.body.len()), (FILE_ROOM, 0));
    assert_eq!(answer(&BoxAsk::Room, &reply(KEEP, 0, &[0, 0])), None, "an answer to another call");
    assert_eq!(answer(&BoxAsk::Room, b"NBX2nonsense"), None, "not a box frame");
}

#[test]
fn the_window_asks_where_the_chats_stand_when_it_starts() {
    assert_eq!(Model::new().box_out, [BoxAsk::Keep(KEEP_STATE)]);
    let mut m = ready();
    answered(&mut m, &BoxAsk::Keep(KEEP_STATE), KEEP, 0, &[KEPT_LIVE, SAVED_NOT_YET]);
    assert_eq!(word(&m.home), Some("live"));
}

#[test]
fn keep_keeps_and_the_header_says_whether_they_are_saved() {
    let mut m = ready();
    line(&mut m, "/keep");
    assert_eq!(m.box_out, [BoxAsk::Keep(KEEP_ON)]);
    for (saved, said) in [
        (SAVED_NOT_YET, "saving"),
        (SAVED_UNFINISHED, "not saved yet"),
        (SAVED_NEAR_FULL, "saved, nearly out of room"),
        (SAVED_DONE, "saved"),
    ] {
        answered(&mut m, &BoxAsk::Keep(KEEP_ON), KEEP, 0, &[KEPT_KEPT, saved]);
        assert_eq!(word(&m.home), Some(said));
        assert_eq!(keep_word(KEPT_KEPT, saved), said);
    }
    answered(&mut m, &BoxAsk::Keep(KEEP_ON), KEEP, E_NOHOME, &[]);
    assert_eq!(m.notice, format!("the box did not keep the chats: {}", says(E_NOHOME)));
    assert_eq!(word(&m.home), Some("saved"), "a refusal changes nothing");
}

#[test]
fn forget_asks_first_and_only_enter_forgets() {
    let mut m = ready();
    line(&mut m, "/forget");
    assert!(m.box_out.is_empty(), "nothing forgotten before the answer");
    assert_eq!(m.notice, FORGET_ASK);
    m.on_key(Key::Esc);
    assert!(m.box_out.is_empty() && m.confirm.is_none());
    line(&mut m, "/forget");
    m.on_key(Key::Char('m'));
    assert!(m.box_out.is_empty(), "M is not Enter");
    line(&mut m, "/forget");
    m.on_key(Key::Enter);
    assert_eq!(m.box_out, [BoxAsk::Keep(KEEP_FORGET)]);
    answered(&mut m, &BoxAsk::Keep(KEEP_FORGET), KEEP, 0, &[KEPT_LIVE, SAVED_NOT_YET]);
    assert_eq!(word(&m.home), Some("live"));
}

#[test]
fn room_says_what_is_taken_and_free() {
    let mut m = ready();
    line(&mut m, "/room");
    assert_eq!(m.box_out, [BoxAsk::Room]);
    let mut body = Vec::new();
    body.extend_from_slice(&(3u64 * 1_048_576).to_le_bytes());
    body.extend_from_slice(&(64u64 * 1_048_576).to_le_bytes());
    answered(&mut m, &BoxAsk::Room, FILE_ROOM, 0, &body);
    assert_eq!(m.notice, "files take 3 MiB of 64 MiB; 61 MiB free");
    assert_eq!(room_words(500, 400), "files take 500 bytes of 400 bytes; 0 bytes free");
    answered(&mut m, &BoxAsk::Room, FILE_ROOM, E_BUSY, &[]);
    assert_eq!(m.notice, format!("the box did not say its room: {}", says(E_BUSY)));
}

/// `/keep` on a boot whose disk keeps nothing: the box could not store the
/// home, and the window says why it may be and what to do, where it said
/// only that a file could not be stored. A `/forget` that fails says its own.
#[test]
fn a_keep_the_box_could_not_store_says_why_and_what_to_do() {
    use crate::model::says::NOT_KEPT;
    use nonos_serve_wire::boxed::E_IO;
    let mut m = ready();
    answered(&mut m, &BoxAsk::Keep(KEEP_ON), KEEP, E_IO, &[]);
    assert_eq!(m.notice, NOT_KEPT);
    assert!(NOT_KEPT.contains("keeps nothing") && NOT_KEPT.contains("type /keep again"));
    answered(&mut m, &BoxAsk::Keep(KEEP_FORGET), KEEP, E_IO, &[]);
    assert_eq!(m.notice, format!("the box did not keep the chats: {}", says(E_IO)));
}

/// The name screen says how to keep the chats past a power off.
#[test]
fn the_name_screen_says_how_to_keep_the_chats() {
    use crate::model::says::HOME_LIVE;
    assert!(HOME_LIVE.contains("powers off") && HOME_LIVE.contains("type /keep"));
}

const APP: &str = include_str!("../../capsule_simplex_ui/src/ui/app.rs");
const BOX_CALL: &str = include_str!("../../capsule_simplex_ui/src/serve/boxcall.rs");

#[test]
fn closing_the_window_saves_kept_chats_and_only_kept_ones() {
    let mut m = ready();
    assert_eq!(m.closing(), None, "before the box said where they stand");
    answered(&mut m, &BoxAsk::Keep(KEEP_STATE), KEEP, 0, &[KEPT_LIVE, SAVED_NOT_YET]);
    assert_eq!(m.closing(), None, "chats of the session alone");
    for saved in [SAVED_NOT_YET, SAVED_UNFINISHED, SAVED_NEAR_FULL, SAVED_DONE] {
        answered(&mut m, &BoxAsk::Keep(KEEP_STATE), KEEP, 0, &[KEPT_KEPT, saved]);
        assert_eq!(m.closing(), Some(BoxAsk::Keep(KEEP_SAVE)));
    }
    let f = BoxAsk::Keep(KEEP_SAVE).frame().unwrap();
    let got = box_decode(&f).unwrap();
    assert_eq!((got.op, got.body), (KEEP, &[KEEP_SAVE][..]));
    line(&mut m, "/forget");
    m.on_key(Key::Enter);
    answered(&mut m, &BoxAsk::Keep(KEEP_FORGET), KEEP, 0, &[KEPT_LIVE, SAVED_NOT_YET]);
    assert_eq!(m.closing(), None, "forgotten chats are not saved");
}

#[test]
fn the_close_asks_the_save_and_closes_whatever_it_answers() {
    let at = APP.find("fn close_requested(&mut self) -> bool {").expect("the window closes it");
    let body = &APP[at..at + APP[at..].find("\n    }\n").unwrap()];
    assert!(body.contains("if let Some(ask) = self.model.closing() {"));
    assert!(body.contains("let _ = crate::serve::boxcall::box_call(&ask);"));
    assert!(body.trim_end().ends_with("true"), "it never keeps the window");
    assert!(BOX_CALL.contains("BoxAsk::Keep(KEEP_SAVE) => SAVE_WAIT_MS,"));
    assert!(
        BOX_CALL.contains("const SAVE_WAIT_MS: u64 = 5_000;"),
        "no longer than the shell waits"
    );
}

#[test]
fn kept_chats_are_asked_after_every_keep_look_one_ask_at_a_time() {
    use crate::model::box_ask::BoxAsk;
    use crate::model::keep::KEEP_LOOK_MS;
    use nonos_serve_wire::boxed::KEEP_STATE;
    let mut m = crate::model::state::Model::new();
    m.box_out.clear();
    m.look_keep(KEEP_LOOK_MS);
    assert!(m.box_out.is_empty(), "nothing kept, nothing asked");
    m.home = alloc::string::String::from("not saved yet");
    m.look_keep(KEEP_LOOK_MS);
    assert_eq!(m.box_out, [BoxAsk::Keep(KEEP_STATE)]);
    m.look_keep(3 * KEEP_LOOK_MS);
    assert_eq!(m.box_out.len(), 1, "one ask at a time");
    m.box_out.clear();
    m.look_keep(KEEP_LOOK_MS + KEEP_LOOK_MS - 1);
    assert!(m.box_out.is_empty(), "not before KEEP_LOOK_MS");
    m.look_keep(2 * KEEP_LOOK_MS);
    assert_eq!(m.box_out, [BoxAsk::Keep(KEEP_STATE)]);
    let app = include_str!("../../capsule_simplex_ui/src/ui/app.rs");
    assert!(app.contains("self.model.look_keep(now);"));
}

#[test]
fn the_wait_for_the_channel_and_the_list_is_said_past_its_bound_and_counted_while_up() {
    use crate::model::focus::Conn;
    use crate::model::says::{LINK_DOWN, LINK_DOWN_LONG, LINK_LONG_MS, LINK_WAITING_LONG};
    let mut m = crate::model::state::Model::new();
    m.note_link(0, false);
    m.note_link(10 * LINK_LONG_MS, false);
    assert_eq!(m.link_header(), LINK_DOWN, "the core starting is not this wait");
    m.note_link(10 * LINK_LONG_MS, true);
    m.note_link(11 * LINK_LONG_MS - 1, true);
    assert_eq!(m.link_header(), LINK_DOWN);
    m.note_link(11 * LINK_LONG_MS, true);
    assert_eq!(m.link_header(), LINK_DOWN_LONG);
    m.conn = Conn::Waiting;
    assert_eq!(m.link_header(), LINK_WAITING_LONG);
    m.conn = Conn::Ready;
    m.note_link(12 * LINK_LONG_MS, true);
    assert_eq!(m.link_header(), "", "nothing once the chats are there");
    m.conn = Conn::Waiting;
    m.note_link(12 * LINK_LONG_MS + 1, true);
    assert_eq!(m.link_header(), crate::model::says::LINK_WAITING, "counted again from then");
    let app = include_str!("../../capsule_simplex_ui/src/ui/app.rs");
    assert!(app.contains("self.model.note_link(now, up);"));
    let header = include_str!("../../capsule_simplex_ui/src/ui/paint_header.rs");
    assert!(header.contains("let carrier = model.link_header();"));
}
