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

//! A session opened on a shared prefix moves with the prefix named in its
//! image: where the prefix is held it opens on it, where it is not the
//! prefix is run again from the tokens of the image, and either way the
//! session makes the tokens and receipt it would have made where it was.
//! An engine told to open it without running the prefix opens nothing.

use super::engine::{ask, spec, ID};
use super::forward::{open, Open};
use tide_abi::{errno, KvBits, Receipt};
use tide_engine::engine::{Engine, Resident, SessionSpec};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

const PROJECT: [u32; 4] = [1, 2, 3, 4];

fn ctx<'a>(m: &'a Open, store: &'a Whole<'a>) -> Ctx<'a> {
    Ctx { pool: &Serial, kernels: &SCALAR, store, cfg: &m.cfg, refs: &m.refs }
}

/// How the session gets to the second engine, if it moves.
#[derive(Clone, Copy)]
enum Move {
    Stays,
    ToHolder,
    ToBare,
}

/// The tokens and receipt of 10 tokens on [6, 7, 8] in a session on
/// `PROJECT`, moved after 2 waves as `how` says.
fn told(bits: KvBits, how: Move) -> (Vec<u32>, Receipt) {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(ctx(&m, &store));
    let mut e = Engine::new(m.cfg, ID);
    let prefix = e.put_prefix(&mut run, &PROJECT, bits).unwrap().0;
    let mut s = e.open_session(SessionSpec { prefix, kv_bits: bits, ..spec(21) }).unwrap();
    let mut r = e.submit(s, ask(&[6, 7, 8], 10)).unwrap();
    e.step(&mut run, None, 4).unwrap();
    e.step(&mut run, None, 4).unwrap();
    let mut tokens = e.poll(s, 100).unwrap().0;
    if !matches!(how, Move::Stays) {
        let image = e.depart(s, usize::MAX).unwrap();
        e = Engine::new(m.cfg, ID);
        let arrived = match how {
            Move::ToHolder => {
                e.put_prefix(&mut run, &PROJECT, bits).unwrap();
                e.arrive(&image).unwrap()
            }
            _ => e.arrive_on(&mut run, &image).unwrap(),
        };
        (s, r) = (arrived.0, arrived.1.unwrap());
    }
    while e.step(&mut run, None, 4).unwrap() > 0 {}
    tokens.extend(e.poll(s, 100).unwrap().0);
    (tokens, e.receipt(r).unwrap())
}

#[test]
fn a_session_on_a_prefix_moves_with_its_receipt() {
    for bits in [KvBits::F16, KvBits::Q8] {
        let stayed = told(bits, Move::Stays);
        assert_eq!(stayed.0.len(), 10);
        assert_ne!(stayed.1.prefix, [0; 32], "the receipt names the prefix");
        assert_eq!(told(bits, Move::ToHolder), stayed, "{bits:?} to a holder");
        assert_eq!(told(bits, Move::ToBare), stayed, "{bits:?} run again");
    }
}

#[test]
fn a_session_on_a_prefix_not_held_opens_only_with_a_runner() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(ctx(&m, &store));
    let mut e = Engine::new(m.cfg, ID);
    let prefix = e.put_prefix(&mut run, &PROJECT, KvBits::F16).unwrap().0;
    let s = e.open_session(SessionSpec { prefix, ..spec(21) }).unwrap();
    let image = e.depart(s, usize::MAX).unwrap();
    let mut bare = Engine::new(m.cfg, ID);
    assert_eq!(bare.arrive(&image).err(), Some(errno::ENOENT));
    assert_eq!(bare.status(0).sessions_alive, 0, "nothing opened");
    bare.put_prefix(&mut run, &PROJECT, KvBits::Q8).unwrap();
    assert!(bare.arrive(&image).is_err(), "a prefix at another width");
    assert!(bare.arrive_on(&mut run, &image).is_ok());
    assert_eq!(bare.status(0).sessions_alive, 1);
    let plain = e.open_session(spec(22)).unwrap();
    let image = e.depart(plain, usize::MAX).unwrap();
    let mut other = Engine::new(m.cfg, ID);
    assert!(other.arrive_on(&mut run, &image).is_ok(), "no prefix to run");
}
