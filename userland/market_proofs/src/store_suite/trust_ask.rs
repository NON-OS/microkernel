// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Enter on an app built here that is not vouched for asks the shell to
//! trust its developer key: the exact body and frame, which listings ask,
//! which answer is read, and the sentence for each answer.

use nonos_market_proto::Release;

use super::fixture::{described, listing};
use crate::store::listing::Listing;
use crate::store::trust_ask::{answer, body, body_of, request, wants, OP_ASK_TRUST_KEY};
use crate::store::trust_said::{said, Trust, E_BUSY, E_INVAL, E_PERM};

const KEY: [u8; 32] = [7; 32];

#[test]
fn the_body_is_the_key_the_name_length_the_name_and_the_id() {
    let got = body(&KEY, b"Hello", b"community.hello").unwrap();
    let want = [&KEY[..], &[5], b"Hello", b"community.hello"].concat();
    assert_eq!(got, want);
    assert_eq!(got[32], 5, "the length byte");
}

#[test]
fn a_long_or_unprintable_name_is_cut_to_64_printable_bytes() {
    let got = body(&KEY, &[b'a'; 90], b"community.a").unwrap();
    assert_eq!((got[32], &got[33..97]), (64, &[b'a'; 64][..]));
    assert_eq!(&got[97..], b"community.a");
    let got = body(&KEY, b"H\x00i\xff\n!", b"community.a").unwrap();
    assert_eq!(&got[32..37], b"\x03Hi!c");
    assert_eq!(body(&KEY, b"\x00\x7f\xc3\xa9", b"community.a"), None, "none printable");
    assert_eq!(body(&KEY, b"", b"community.a"), None, "no name");
}

#[test]
fn an_id_the_shell_would_refuse_is_never_sent() {
    let long = [&b"community."[..], &[b'a'; 55][..]].concat();
    for id in [&b"community."[..], b"linux.hello", b"community.a b", b"community.\x01", &long] {
        assert_eq!(body(&KEY, b"A", id), None, "{id:?}");
    }
    assert!(body(&KEY, b"A", &long[..64]).is_some(), "64 bytes is the most");
}

#[test]
fn the_frame_is_the_shell_header_then_the_body() {
    let tx = request(OP_ASK_TRUST_KEY, 0x0102_0304, b"xyz").unwrap();
    let head = [0x48, 0x53, 0x44, 0x4E, 1, 0, 0x16, 0, 0, 0, 0, 0, 4, 3, 2, 1, 3, 0, 0, 0];
    assert_eq!(tx, [&head[..], b"xyz"].concat());
}

fn reply(op: u16, id: u32, status: i32) -> Vec<u8> {
    let mut rx = vec![0x48, 0x53, 0x44, 0x4E, 1, 0];
    rx.extend_from_slice(&op.to_le_bytes());
    rx.extend_from_slice(&[0; 4]);
    rx.extend_from_slice(&id.to_le_bytes());
    rx.extend_from_slice(&4u32.to_le_bytes());
    rx.extend_from_slice(&status.to_le_bytes());
    rx
}

#[test]
fn only_the_answer_to_this_request_is_read() {
    let op = OP_ASK_TRUST_KEY;
    assert_eq!(answer(&reply(op, 9, 0), op, 9), Some(0));
    assert_eq!(answer(&reply(op, 9, E_BUSY), op, 9), Some(E_BUSY));
    assert_eq!(answer(&reply(op, 9, 0), op, 8), None, "another request");
    assert_eq!(answer(&reply(0x0011, 9, 0), op, 9), None, "another op");
    assert_eq!(answer(&reply(op, 9, 0)[..23], op, 9), None, "cut short");
    let mut bad = reply(OP_ASK_TRUST_KEY, 9, 0);
    bad[0] ^= 1;
    assert_eq!(answer(&bad, OP_ASK_TRUST_KEY, 9), None, "not the shell magic");
}

fn shown(id: &[u8], read: bool, vouched: bool) -> Listing {
    let mut l = described(listing(id, b"Hello"), b"d");
    let release = || Release {
        version: b"community.hello@1".to_vec(),
        note: vec![],
        package: [0; 32],
        proof_anchors: vec![],
    };
    l.known.release = read.then(release);
    l.known.vouched = vouched;
    l
}

#[test]
fn only_an_app_built_here_and_not_vouched_for_asks() {
    assert!(wants(&shown(b"community.hello", true, false)));
    assert!(!wants(&shown(b"community.hello", true, true)), "vouched: Enter starts it");
    assert!(!wants(&shown(b"community.hello", false, false)), "release not read yet");
    for id in [&b"linux.hello"[..], b"nonos.hello", b"hello"] {
        assert!(!wants(&shown(id, true, false)), "{id:?}");
    }
}

#[test]
fn the_body_of_a_listing_carries_its_publisher_key() {
    let l = shown(b"community.hello", true, false);
    let key = l.known.detail.as_ref().unwrap().publisher_key;
    assert_eq!(body_of(&l), body(&key, b"Hello", b"community.hello"));
    assert_eq!(body_of(&listing(b"community.hello", b"Hello")), None, "no key known");
}

#[test]
fn each_answer_reads_as_its_own_sentence() {
    let s = |t| core::str::from_utf8(said(t)).unwrap();
    assert_eq!(s(Trust::Said(0)), "the system asks you to trust its developer key");
    assert_eq!(s(Trust::Said(E_BUSY)), "another prompt is open: answer it, then press Enter");
    let no = "the system did not ask: ";
    assert_eq!(s(Trust::Said(E_PERM)), [no, "only the Marketplace may ask it"].concat());
    assert_eq!(s(Trust::Said(E_INVAL)), [no, "it could not read the key, name or id"].concat());
    assert_eq!(s(Trust::Said(-38)), [no, "the desktop refused the request"].concat());
    assert_eq!(s(Trust::Silent), [no, "the desktop did not answer"].concat());
    let none = [no, "this listing has no key, printable name or usable id"].concat();
    assert_eq!(s(Trust::Unsendable), none);
}
