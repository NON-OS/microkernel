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

//! tokenize and detokenize: the text of an agent as the tokens of an open
//! model and back, answered with the vocabulary of the host; refused for a
//! model not open, a host with no vocabulary, text that is not UTF-8, damaged
//! padding, or more than the bounds.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{errno, pack_text, text_words, unpack_text, Ids, Op, Reader, Text, TextTokens};
use tide_engine::service::Service;

fn words(text: &[u8]) -> Vec<u32> {
    let mut w = vec![0; text_words(text.len() as u32) as usize];
    pack_text(text, &mut w).unwrap();
    w
}

fn ask(model: u32, chat: u32, text: &[u8]) -> Text {
    Text { model, chat, n_bytes: text.len() as u32 }
}

#[test]
fn text_becomes_tokens_and_tokens_text() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    h.words = true;
    let mut s = Service::default();
    let m = open_model(&mut s, &mut h, kept[0].sha256);
    let text = "déf add".as_bytes();
    let (st, body) = call(&mut s, &mut h, Op::Tokenize, &ask(m, 1, text), &[&words(text)]);
    assert_eq!(st, 0);
    let mut r = Reader::new(&body);
    let t: TextTokens = tide_abi::Body::get(&mut r).unwrap();
    let ids: Vec<u32> = r.tokens(t.n_tokens).unwrap().iter().collect();
    let stop: Vec<u32> = r.tokens(t.n_stop).unwrap().iter().collect();
    let mut want = vec![300];
    want.extend(text.iter().map(|b| u32::from(*b)));
    want.push(301);
    assert_eq!((ids.clone(), stop), (want, vec![302]), "one user turn of the chat template");
    let (st, body) = call(
        &mut s,
        &mut h,
        Op::Detokenize,
        &Ids { model: m, n_tokens: ids.len() as u32 },
        &[&ids],
    );
    assert_eq!(st, 0);
    let mut r = Reader::new(&body);
    let back: Text = tide_abi::Body::get(&mut r).unwrap();
    assert_eq!((back.model, back.chat), (m, 0));
    let packed: Vec<u32> = r.tokens(text_words(back.n_bytes)).unwrap().iter().collect();
    let mut out = vec![0u8; back.n_bytes as usize];
    unpack_text(&packed, back.n_bytes, &mut out).unwrap();
    assert_eq!(out, text, "the special tokens left out");
    let (st, body) = call(&mut s, &mut h, Op::Tokenize, &ask(m, 0, b"ab"), &[&words(b"ab")]);
    assert_eq!((st, body.len()), (0, 8 + 8), "plain text: two tokens, no stop");
}

#[test]
fn tokenize_is_refused_by_reason() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut s = Service::default();
    let m = open_model(&mut s, &mut h, kept[0].sha256);
    let ab = words(b"ab");
    assert_eq!(
        call(&mut s, &mut h, Op::Tokenize, &ask(m, 0, b"ab"), &[&ab]).0,
        errno::ENOSYS,
        "no vocabulary"
    );
    assert_eq!(
        call(&mut s, &mut h, Op::Detokenize, &Ids { model: m, n_tokens: 1 }, &[&[97]]).0,
        errno::ENOSYS
    );
    h.words = true;
    assert_eq!(
        call(&mut s, &mut h, Op::Tokenize, &ask(m + 7, 0, b"ab"), &[&ab]).0,
        errno::ENOENT,
        "no such model"
    );
    assert_eq!(
        call(&mut s, &mut h, Op::Detokenize, &Ids { model: m + 7, n_tokens: 1 }, &[&[97]]).0,
        errno::ENOENT
    );
    let bad = words(&[0xff, 0xfe]);
    assert_eq!(
        call(&mut s, &mut h, Op::Tokenize, &ask(m, 0, &[0xff, 0xfe]), &[&bad]).0,
        errno::EINVAL,
        "not UTF-8"
    );
    let dirty = [u32::from_le_bytes([b'a', b'b', 7, 0])];
    assert_eq!(
        call(&mut s, &mut h, Op::Tokenize, &ask(m, 0, b"ab"), &[&dirty]).0,
        errno::EINVAL,
        "padding"
    );
    assert_eq!(
        counted(&mut s, &mut h, Op::Tokenize, &ask(m, 0, b""), 8, 256 * 1024 + 1),
        errno::E2BIG
    );
    assert_eq!(
        counted(&mut s, &mut h, Op::Detokenize, &Ids { model: m, n_tokens: 0 }, 4, 64 * 1024 + 1),
        errno::E2BIG
    );
}

/// A call whose count field at `at` of its body says `n` with nothing after
/// it: the bound is read before any of the tail.
fn counted<B: tide_abi::Body>(
    s: &mut Service,
    h: &mut Tiny,
    op: Op,
    body: &B,
    at: usize,
    n: u32,
) -> i32 {
    let mut req = vec![0u8; 256];
    let len = tide_abi::write(&mut req, tide_abi::Frame::request(op), body, &[]).unwrap();
    req[tide_abi::Frame::SIZE + at..tide_abi::Frame::SIZE + at + 4]
        .copy_from_slice(&n.to_le_bytes());
    let mut out = vec![0u8; 4096];
    let m = s.handle(1, h, &req[..len], &mut out).unwrap();
    tide_abi::read(&out[..m]).unwrap().frame.status
}

#[test]
fn text_rides_four_bytes_a_word() {
    assert_eq!(text_words(0), 0);
    assert_eq!(text_words(5), 2);
    let w = words(b"abcde");
    assert_eq!(w, [u32::from_le_bytes(*b"abcd"), u32::from(b'e')]);
    let mut out = [0u8; 5];
    unpack_text(&w, 5, &mut out).unwrap();
    assert_eq!(&out, b"abcde");
    assert!(unpack_text(&w, 4, &mut [0u8; 4]).is_err(), "a word too many");
    assert!(pack_text(b"abc", &mut [0u32; 2]).is_err());
    assert!(
        tide_abi::Body::get(&mut Reader::new(&[0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))
            .map(|t: Text| t)
            .is_err(),
        "chat past 1"
    );
}
