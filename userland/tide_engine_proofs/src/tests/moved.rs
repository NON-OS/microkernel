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
//! A session that sleeps mid-request and wakes makes the tokens and receipt
//! A session moved between two engines mid-task makes the tokens it would
//! have made where it was, at every cache width, and has the same
//! receipt; it runs in one place; its next request goes on from the same
//! context; and an image that was changed, cut or made on another model
//! opens nothing.

use super::engine::{ask, spec, ID};
use super::forward::{open, Open};
use super::hibernate::Shelf;
use tide_abi::{errno, KvBits, Receipt};
use tide_engine::engine::{Engine, ModelId, Resident, SessionSpec};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

fn ctx<'a>(m: &'a Open, store: &'a Whole<'a>) -> Ctx<'a> {
    Ctx { pool: &Serial, kernels: &SCALAR, store, cfg: &m.cfg, refs: &m.refs }
}

/// The tokens and receipt of 10 tokens on [6, 7, 8], then the tokens of 5
/// more on [9]; the session moves to a second engine after `move_after`
/// waves of the first request (never when None), and again between the two.
fn told(bits: KvBits, move_after: Option<usize>) -> (Vec<u32>, Receipt, Vec<u32>) {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(ctx(&m, &store));
    let mut e = Engine::new(m.cfg, ID);
    let mut s = e.open_session(SessionSpec { kv_bits: bits, ..spec(21) }).unwrap();
    let mut r = e.submit(s, ask(&[6, 7, 8], 10)).unwrap();
    let mut tokens = Vec::new();
    for wave in 0.. {
        if Some(wave) == move_after {
            tokens.extend(e.poll(s, 2).unwrap().0);
            let image = e.depart(s, usize::MAX).unwrap();
            assert_eq!(e.poll(s, 100).err(), Some(errno::ENOENT), "it runs in one place");
            assert_eq!(e.step(&mut run, None, 4).unwrap(), 0);
            e = Engine::new(m.cfg, ID);
            let (session, request) = e.arrive(&image).unwrap();
            (s, r) = (session, request.unwrap());
        }
        if e.step(&mut run, None, 4).unwrap() == 0 {
            break;
        }
    }
    tokens.extend(e.poll(s, 100).unwrap().0);
    let receipt = e.receipt(r).unwrap();
    if move_after.is_some() {
        let image = e.depart(s, usize::MAX).unwrap();
        e = Engine::new(m.cfg, ID);
        s = e.arrive(&image).unwrap().0;
    }
    e.submit(s, ask(&[9], 5)).unwrap();
    while e.step(&mut run, None, 4).unwrap() > 0 {}
    (tokens, receipt, e.poll(s, 100).unwrap().0)
}

#[test]
fn a_moved_session_makes_the_tokens_it_would_have_made() {
    for bits in [KvBits::F16, KvBits::Q8, KvBits::Q4] {
        let stayed = told(bits, None);
        assert_eq!((stayed.0.len(), stayed.2.len()), (10, 5));
        for after in [0, 1, 4, 9] {
            assert_eq!(told(bits, Some(after)), stayed, "{bits:?} moved after {after}");
        }
    }
}

#[test]
fn a_changed_or_cut_image_or_one_of_another_model_opens_nothing() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(ctx(&m, &store));
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(21)).unwrap();
    e.submit(s, ask(&[6, 7, 8], 10)).unwrap();
    e.step(&mut run, None, 4).unwrap();
    let image = e.depart(s, usize::MAX).unwrap();
    for at in 0..image.len() {
        let mut bad = image.clone();
        bad[at] ^= 0x40;
        assert_eq!(e.arrive(&bad).err(), Some(errno::EIO), "byte {at}");
        assert_eq!(e.arrive(&image[..at]).err(), Some(errno::EIO), "cut at {at}");
    }
    let mut other = Engine::new(m.cfg, ModelId { sha256: [8; 32], ..ID });
    assert_eq!(other.arrive(&image).err(), Some(errno::EINVAL));
    assert_eq!((e.status(0).sessions_alive, other.status(0).sessions_alive), (0, 0));
    assert!(e.arrive(&image).is_ok());
}

#[test]
fn a_session_on_a_prefix_or_asleep_does_not_move() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(ctx(&m, &store));
    let mut e = Engine::new(m.cfg, ID);
    let prefix = e.put_prefix(&mut run, &[1, 2, 3, 4], KvBits::F16).unwrap().0;
    let on_prefix = e.open_session(SessionSpec { prefix, ..spec(21) }).unwrap();
    assert_eq!(e.depart(on_prefix, usize::MAX).err(), Some(errno::EINVAL));
    let asleep = e.open_session(spec(22)).unwrap();
    e.hibernate(asleep, &mut Shelf::default()).unwrap();
    assert_eq!(e.depart(asleep, usize::MAX).err(), Some(errno::EBUSY));
    assert_eq!(e.depart(99, usize::MAX).err(), Some(errno::ENOENT));
    let long = e.open_session(spec(23)).unwrap();
    assert_eq!(e.depart(long, 1).err(), Some(errno::E2BIG), "an image past the room");
    assert_eq!(e.status(0).sessions_alive, 3, "a session that does not move stays");
}
