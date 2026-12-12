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

//! ASK_REVIEW from the Marketplace: which reviews raise the prompt, what
//! Post sends the market, and the words said before and after.

use nonos_market_proto::{parse_write_review, write_review_body, HDR_LEN, MAGIC, OP_WRITE_REVIEW};

use crate::protocol::{OP_ASK_REVIEW, OP_ASK_TRUST_KEY};
use crate::state::review_ask::{check, decode, write_frame, write_status, Refusal};
use crate::state::review_words::{answered, body, NOT_POSTED, SIGNED};

fn ask(listing: &[u8], stars: u8, text: &[u8]) -> Vec<u8> {
    write_review_body(listing, stars, text).unwrap()
}

#[test]
fn a_well_formed_review_from_the_store_raises_the_prompt() {
    assert_eq!(OP_ASK_REVIEW, 0x0018);
    assert_ne!(OP_ASK_REVIEW, OP_ASK_TRUST_KEY);
    let got = check(true, &ask(b"community.hello", 4, "Fast, caf\u{e9}.".as_bytes()), false, 7);
    let got = got.unwrap();
    assert_eq!((got.listing.as_slice(), got.stars, got.raised), (&b"community.hello"[..], 4, 7));
    assert_eq!(got.text, "Fast, caf\u{e9}.".as_bytes());
    assert!(decode(&ask(b"nonos.files", 1, b""), 0).is_some(), "stars alone");
    assert!(decode(&ask(&[b'a'; 128], 5, &[b'x'; 1024]), 0).is_some(), "both at their most");
}

#[test]
fn every_refusal_and_its_order() {
    let good = ask(b"community.hello", 3, b"ok");
    assert_eq!(check(false, &good, false, 0).err(), Some(Refusal::NotStore));
    assert_eq!(check(false, b"", true, 0).err(), Some(Refusal::NotStore), "sender first");
    assert_eq!(check(true, b"", true, 0).err(), Some(Refusal::Malformed), "then the body");
    assert_eq!(check(true, &good, true, 0).err(), Some(Refusal::Busy), "one prompt at a time");
    for cut in 0..good.len() - 2 {
        assert!(decode(&good[..cut], 0).is_none(), "{cut} bytes");
    }
    for stars in [0, 6, 255] {
        assert!(decode(&ask(b"community.hello", stars, b"ok"), 0).is_none(), "{stars} stars");
    }
    let long_id = [b'a'; 129];
    for id in [&b""[..], b"Community.x", b"community hello", b"caf\xc3\xa9", &long_id] {
        assert!(decode(&ask(id, 3, b"ok"), 0).is_none(), "{}", String::from_utf8_lossy(id));
    }
    let long_text = [b'x'; 1025];
    let hidden = ["a\nb", "tab\there", "flip \u{202e}gnp.exe", "zero\u{200b}width", "\u{feff}"];
    for text in hidden.iter().map(|t| t.as_bytes()).chain([&b"\xff"[..], &long_text]) {
        assert!(decode(&ask(b"community.hello", 3, text), 0).is_none(), "{text:?}");
    }
    let marks = "e\u{301}\u{301}\u{301}\u{301}\u{301}";
    assert!(decode(&ask(b"community.hello", 3, marks.as_bytes()), 0).is_none(), "five marks");
}

#[test]
fn post_sends_the_market_exactly_what_the_prompt_showed() {
    let shown = decode(&ask(b"community.hello", 5, b"Works offline."), 0).unwrap();
    let tx = write_frame(&shown, 0x1234).unwrap();
    assert_eq!(&tx[0..4], &MAGIC.to_le_bytes());
    assert_eq!(&tx[6..8], &OP_WRITE_REVIEW.to_le_bytes());
    assert_eq!(OP_WRITE_REVIEW, 14);
    assert_eq!(&tx[12..16], &0x1234u32.to_le_bytes());
    let len = u32::from_le_bytes(tx[16..20].try_into().unwrap()) as usize;
    assert_eq!(tx.len(), HDR_LEN + len);
    let sent = parse_write_review(&tx[HDR_LEN..]).unwrap();
    assert_eq!(sent, (&b"community.hello"[..], 5, &b"Works offline."[..]));
}

fn reply(op: u16, id: u32, status: i32) -> Vec<u8> {
    let shown = decode(&ask(b"community.hello", 5, b""), 0).unwrap();
    let mut rx = write_frame(&shown, id).unwrap()[..HDR_LEN].to_vec();
    rx[6..8].copy_from_slice(&op.to_le_bytes());
    rx[16..20].copy_from_slice(&4u32.to_le_bytes());
    rx.extend_from_slice(&status.to_le_bytes());
    rx
}

#[test]
fn only_the_answer_to_this_post_is_read() {
    assert_eq!(write_status(&reply(OP_WRITE_REVIEW, 9, 0), 9), Some(0));
    assert_eq!(write_status(&reply(OP_WRITE_REVIEW, 9, -61), 9), Some(-61));
    assert_eq!(write_status(&reply(OP_WRITE_REVIEW, 8, 0), 9), None, "another request");
    assert_eq!(write_status(&reply(11, 9, 0), 9), None, "another op");
    assert_eq!(write_status(&reply(OP_WRITE_REVIEW, 9, 0)[..20], 9), None, "cut short");
}

#[test]
fn the_prompt_and_the_toasts_say_what_happens_in_words() {
    let said = body("community.hello", 4, "Fast.");
    assert_eq!(said, format!("community.hello: 4 of 5 stars. \"Fast.\" {SIGNED}"));
    let toast = |status| String::from_utf8(answered(b"community.hello", status)).unwrap();
    assert_eq!(toast(Some(0)), "Posted the review of community.hello");
    let cases = [
        (-61, "the app is not installed here, or names no release"),
        (-116, "the clock, the review key or the reviews of this machine are not ready"),
        (-5, "the disk of this machine did not keep it"),
        (-30, "this boot keeps nothing, so no review key is kept here"),
        (-22, "the market refused the words or the stars"),
        (-90, "this machine keeps reviews of 128 apps already"),
        (-1, "the market takes reviews only from this desktop"),
        (-7, "status -7"),
    ];
    for (status, why) in cases {
        assert_eq!(toast(Some(status)), format!("Review not posted: {why}"));
    }
    assert_eq!(toast(None), "Review not posted: the market did not answer");
    assert_eq!(NOT_POSTED, b"Review not posted");
}
