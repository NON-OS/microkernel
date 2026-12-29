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

//! Attaching a file and saving one through Files and the core's box. The
//! box's room is asked and said before anything is picked, and the pick is
//! held to it; the file moves a chunk at a time with its progress in the
//! header; Files not open, Files going away, the person saying no, a full
//! box, a size that lies and a cancel each stop it in plain words, and a
//! file half put in the box is dropped. A received file saved where the
//! person picked is dropped from the box after, and after a cancel too.

use nonos_pick_wire::{pick_frame, state_body, written_body, E_NOPICK, E_REFUSED, P_OK};
use nonos_serve_wire::boxed::{
    box_put, room_body, BOX_HEADER, E_FULL, FILE_DROP, FILE_GET, FILE_PUT, FILE_ROOM, GET_MAX,
};

use crate::history_tests::{here, item, page};
use crate::model::box_ask::{answer, BoxAsk};
use crate::model::focus::{Focus, Key};
use crate::model::pick_ask::{pick_answer, PickAsk};
use crate::model::state::Model;
use crate::model::transfer::*;
use crate::proto::cmd::Cmd;

const FILES: u32 = 9;

fn line(m: &mut Model, text: &str) {
    (m.focus, m.compose) = (Focus::Compose, String::from(text));
    m.submit();
}

fn box_says(m: &mut Model, op: u8, status: u8, body: &[u8]) -> BoxAsk {
    let ask = m.box_out.remove(0);
    assert_eq!(ask.op(), op, "{ask:?}");
    let mut out = vec![0u8; BOX_HEADER + body.len()];
    let n = box_put(&mut out, op, status, body).unwrap();
    let a = answer(&ask, &out[..n]).unwrap();
    m.box_answered(&ask, &a);
    ask
}

fn files_says(m: &mut Model, pid: u32, status: u8, body: &[u8]) -> PickAsk {
    let ask = m.pick_out.remove(0);
    let a = pick_answer(&ask, &pick_frame(ask.op(), status, body).unwrap(), pid).unwrap();
    m.pick_answered(&ask, Some(&a));
    ask
}

fn room(used: u64, quota: u64) -> Model {
    let mut m = crate::history_tests::opened(1, 3);
    m.box_out.clear();
    m.pick_out.clear();
    line(&mut m, "/attach");
    assert_eq!(m.box_out, [BoxAsk::Room]);
    box_says(&mut m, FILE_ROOM, 0, &room_body(used, quota));
    m
}

/// An attach up to the person's pick of `name`, of `size` bytes.
fn picked(size: u64, name: &str) -> Model {
    let mut m = room(0, 1 << 20);
    files_says(&mut m, FILES, P_OK, &[]);
    m.transfer_tick(1_000);
    files_says(&mut m, FILES, P_OK, &state_body(Some((size, name))));
    m
}

#[test]
fn the_room_is_said_before_the_pick_and_the_file_moves_in_chunks() {
    let mut m = room(3 << 20, 64 << 20);
    assert_eq!(m.pick_out, [PickAsk::Open(61 << 20)]);
    assert_eq!(m.notice, "files have 61 MiB free; pick the file in Files");
    files_says(&mut m, FILES, P_OK, &[]);
    assert_eq!(m.notice, PICK_IN_FILES);
    m.transfer_tick(1_000);
    m.transfer_tick(1_100);
    assert_eq!(m.pick_out, [PickAsk::State], "one ask while one waits");
    files_says(&mut m, FILES, P_OK, &state_body(None));
    m.transfer_tick(1_200);
    assert!(m.pick_out.is_empty(), "no sooner than POLL_MS");
    m.transfer_tick(1_000 + POLL_MS);
    files_says(&mut m, FILES, P_OK, &state_body(Some((50_000, "سفر 🎉.jpg"))));
    assert_eq!(m.pick_out, [PickAsk::Read(0)]);
    let first = vec![7u8; 32_760];
    files_says(&mut m, FILES, P_OK, &first);
    let put = box_says(&mut m, FILE_PUT, 0, &[]);
    assert!(
        matches!(&put, BoxAsk::Put { offset: 0, total: 50_000, name, chunk } if name == "سفر 🎉.jpg" && chunk.len() == 32_760)
    );
    assert_eq!(m.notice, "sending “سفر 🎉.jpg”: 65% of 48 KiB");
    assert_eq!(m.pick_out, [PickAsk::Read(32_760)]);
    files_says(&mut m, FILES, P_OK, &[1u8; 17_240]);
    box_says(&mut m, FILE_PUT, 0, b"/root/files/x");
    assert_eq!(m.outbox.last(), Some(&Cmd::SendFile(here(), "سفر 🎉.jpg".into())));
    assert_eq!((m.transfer.is_none(), m.notice.as_str()), (true, "sending “سفر 🎉.jpg”"));
}

#[test]
fn no_room_or_a_file_larger_than_the_room_sends_nothing() {
    let m = room(5, 5);
    assert_eq!((m.notice.as_str(), m.pick_out.is_empty()), (NO_ROOM, true));
    let mut m = room(0, 100);
    files_says(&mut m, FILES, P_OK, &[]);
    m.transfer_tick(1_000);
    files_says(&mut m, FILES, P_OK, &state_body(Some((200, "big.bin"))));
    assert_eq!(m.pick_out, [PickAsk::End], "the pick ends");
    assert_eq!(m.notice, "“big.bin” is larger than the room left (100 bytes free)");
    assert!(m.transfer.is_none() && m.box_out.is_empty());
}

#[test]
fn files_not_open_or_gone_midway_stops_it_and_drops_the_part() {
    let mut m = room(0, 1 << 20);
    let ask = m.pick_out.remove(0);
    m.pick_answered(&ask, None);
    assert_eq!(m.notice, NO_FILES);
    let mut m = picked(40_000, "a.txt");
    files_says(&mut m, FILES, P_OK, &[0u8; 32_760]);
    box_says(&mut m, FILE_PUT, 0, &[]);
    let ask = m.pick_out.remove(0);
    m.pick_answered(&ask, None);
    assert_eq!(m.notice, FILES_GONE);
    assert_eq!(m.box_out, [BoxAsk::Drop("a.txt".into())]);
    let mut m = picked(40_000, "a.txt");
    files_says(&mut m, FILES + 1, P_OK, &[0u8; 10]);
    assert_eq!(m.notice, FILES_GONE, "a Files started again is not the one picked in");
    assert!(m.box_out.is_empty(), "nothing was put");
}

#[test]
fn a_refusal_or_a_pick_let_go_is_said() {
    let mut m = room(0, 1 << 20);
    files_says(&mut m, FILES, P_OK, &[]);
    m.transfer_tick(1_000);
    files_says(&mut m, FILES, E_REFUSED, &[]);
    assert_eq!((m.notice.as_str(), m.transfer.is_none()), (NOT_PICKED, true));
    let mut m = room(0, 1 << 20);
    files_says(&mut m, FILES, P_OK, &[]);
    m.transfer_tick(1_000);
    files_says(&mut m, FILES, E_NOPICK, &[]);
    assert_eq!(m.notice, LET_GO);
}

#[test]
fn a_name_from_files_that_is_not_plain_stops_the_attach() {
    let mut m = room(0, 1 << 20);
    files_says(&mut m, FILES, P_OK, &[]);
    m.transfer_tick(1_000);
    let mut body = state_body(Some((5, "abcde")));
    body[10] = b'/';
    files_says(&mut m, FILES, P_OK, &body);
    assert!(m.transfer.is_none());
    assert_eq!(m.pick_out, [PickAsk::End]);
    assert!(m.box_out.is_empty());
}

#[test]
fn esc_or_cancel_ends_the_pick_and_drops_what_was_put() {
    let mut m = picked(40_000, "a.txt");
    files_says(&mut m, FILES, P_OK, &[0u8; 32_760]);
    box_says(&mut m, FILE_PUT, 0, &[]);
    m.pick_out.clear();
    assert!(m.on_key(Key::Esc));
    assert_eq!(m.pick_out, [PickAsk::End]);
    assert_eq!(m.box_out, [BoxAsk::Drop("a.txt".into())]);
    assert_eq!(m.notice, "cancelled; nothing was sent");
    line(&mut m, "/cancel");
    assert_eq!(m.notice, "no file is moving");
    let mut m = room(0, 1 << 20);
    line(&mut m, "/attach");
    assert_eq!(m.notice, BUSY);
}

#[test]
fn a_box_that_fills_midway_ends_the_pick_and_drops_the_part() {
    let mut m = picked(70_000, "a.txt");
    files_says(&mut m, FILES, P_OK, &[0u8; 32_760]);
    box_says(&mut m, FILE_PUT, 0, &[]);
    files_says(&mut m, FILES, P_OK, &[0u8; 32_760]);
    box_says(&mut m, FILE_PUT, E_FULL, &[]);
    assert_eq!(m.notice, "nothing was sent: no room left for files");
    assert_eq!(m.pick_out, [PickAsk::End]);
    assert_eq!(m.box_out, [BoxAsk::Drop("a.txt".into())]);
}

fn received(name: &str) -> Model {
    let mut m = crate::history_tests::opened(1, 3);
    let it = item(30, "").replace(
        r#""content":"#,
        &format!(r#""file":{{"fileId":30,"fileName":"{name}","fileSize":12,"fileStatus":{{"type":"rcvComplete"}}}},"content":"#),
    );
    page(&mut m, &[it]);
    m.box_out.clear();
    m.pick_out.clear();
    m
}

#[test]
fn a_received_file_is_saved_where_the_person_picks_then_dropped_from_the_box() {
    let mut m = crate::history_tests::opened(1, 3);
    m.box_out.clear();
    m.pick_out.clear();
    line(&mut m, "/saveas");
    assert_eq!(m.notice, NO_RECEIVED);
    let mut m = received("report.pdf");
    line(&mut m, "/saveas");
    assert_eq!(m.pick_out, [PickAsk::Save(12, "report.pdf".into())]);
    files_says(&mut m, FILES, P_OK, &[]);
    assert_eq!(m.notice, PLACE_IN_FILES);
    m.transfer_tick(1_000);
    files_says(&mut m, FILES, P_OK, &state_body(Some((12, "report.pdf"))));
    assert_eq!(
        m.box_out,
        [BoxAsk::Get { offset: 0, max: GET_MAX as u32, name: "report.pdf".into() }]
    );
    let mut got = 12u64.to_le_bytes().to_vec();
    got.extend_from_slice(b"hello world!");
    box_says(&mut m, FILE_GET, 0, &got);
    assert_eq!(m.pick_out, [PickAsk::Write(0, b"hello world!".to_vec())]);
    files_says(&mut m, FILES, P_OK, &written_body(12));
    assert_eq!(m.box_out, [BoxAsk::Drop("report.pdf".into())]);
    assert_eq!(m.notice, "“report.pdf” is saved where you picked");
    box_says(&mut m, FILE_DROP, 0, &[]);
    assert!(m.transfer.is_none());
}

#[test]
fn a_save_whose_box_copy_lies_about_its_size_or_is_cancelled() {
    let mut m = received("r.txt");
    line(&mut m, "/saveas");
    files_says(&mut m, FILES, P_OK, &[]);
    m.transfer_tick(1_000);
    files_says(&mut m, FILES, P_OK, &state_body(Some((12, "r.txt"))));
    let mut got = 13u64.to_le_bytes().to_vec();
    got.extend_from_slice(b"x");
    box_says(&mut m, FILE_GET, 0, &got);
    assert_eq!(m.notice, "the box's copy is not the size the chat said");
    assert_eq!(m.pick_out, [PickAsk::End]);
    let mut m = received("r.txt");
    line(&mut m, "/saveas");
    files_says(&mut m, FILES, P_OK, &[]);
    line(&mut m, "/cancel");
    assert_eq!(m.notice, "cancelled; nothing was saved");
    assert_eq!(
        (m.pick_out.as_slice(), m.box_out.as_slice()),
        (&[PickAsk::End][..], &[BoxAsk::Drop("r.txt".into())][..])
    );
}

#[test]
fn files_not_open_keeps_the_ask_until_the_window_is_back_in_front() {
    let mut m = room(0, 1 << 20);
    let ask = m.pick_out.remove(0);
    m.pick_answered(&ask, None);
    assert!(NO_FILES.contains("File, then Open Files"), "the way to open Files is named");
    assert!(m.transfer.is_some(), "the ask is kept");
    m.in_front = false;
    m.transfer_tick(1_000);
    m.transfer_tick(1_000 + POLL_MS);
    assert!(m.pick_out.is_empty(), "not asked while Files is in front, which would refuse it");
    m.in_front = true;
    m.transfer_tick(2_000 + POLL_MS);
    assert_eq!(m.pick_out, [PickAsk::Open(1 << 20)], "the same ask, made again");
    files_says(&mut m, FILES, P_OK, &[]);
    assert_eq!(m.notice, PICK_IN_FILES, "the same pick goes on");
}

#[test]
fn an_ask_kept_for_files_ends_after_two_minutes_or_on_esc() {
    let mut m = room(0, 1 << 20);
    let ask = m.pick_out.remove(0);
    m.pick_answered(&ask, None);
    m.transfer_tick(1_000);
    let again = m.pick_out.remove(0);
    m.pick_answered(&again, None);
    assert_eq!(m.notice, NO_FILES, "still not open: still kept");
    m.transfer_tick(1_000 + KEEP_MS);
    assert!(m.transfer.is_some(), "within the time");
    let late = m.pick_out.remove(0);
    m.pick_answered(&late, None);
    m.transfer_tick(1_001 + KEEP_MS);
    assert_eq!((m.notice.as_str(), m.transfer.is_none()), (NOT_OPENED, true));
    let mut m = room(0, 1 << 20);
    let ask = m.pick_out.remove(0);
    m.pick_answered(&ask, None);
    assert!(m.on_key(Key::Esc));
    assert_eq!(m.notice, "cancelled; nothing was sent");
    assert!(m.pick_out.is_empty() && m.box_out.is_empty(), "no pick was open, nothing was put");
}
