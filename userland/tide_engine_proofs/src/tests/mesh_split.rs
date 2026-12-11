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
//! Agents as processes: a session not riding the waves can sleep, its cache

//! A model split by layers between the two machines of a pair. Wherever
//! the split is put, the first machine running its layers, the hidden
//! states crossing the sealed frames of the pair, and the second machine
//! running the rest make the tokens and the receipt the model makes in
//! one place. A link that fails ends the pass with an error, not with
//! other tokens.

use std::cell::RefCell;

use super::engine::{ask, spec, ID};
use super::forward::{open, Open};
use super::mesh_move::{paired, seen};
use tide_abi::Receipt;
use tide_engine::engine::{Engine, Resident, Runner, Split};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_engine::tide::IoError;
use tide_mesh::{gather_states, send_states, states, MeshError, Pair};

/// The states sent by the first machine of a pair and read by the second.
fn crossed(pairs: &RefCell<(Pair, Pair)>, h: &[f32], harm: bool) -> Result<Vec<f32>, MeshError> {
    let (a, b) = &mut *pairs.borrow_mut();
    let mut frames = send_states(a, h)?;
    if harm {
        frames[0][9] ^= 1;
    }
    let mut gather = gather_states();
    for frame in &frames {
        if let Some(bytes) = gather.take(b, &seen(1), frame)? {
            return states(&bytes);
        }
    }
    Err(MeshError::Damaged)
}

/// Ten tokens on [6, 7, 8] and five more on [9], with their receipt.
fn told(m: &Open, run: &mut dyn Runner) -> Result<(Vec<u32>, Receipt), IoError> {
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(21)).unwrap();
    let r = e.submit(s, ask(&[6, 7, 8], 10)).unwrap();
    while e.step(run, None, 4)? > 0 {}
    let mut tokens = e.poll(s, 100).unwrap().0;
    e.submit(s, ask(&[9], 5)).unwrap();
    while e.step(run, None, 4)? > 0 {}
    tokens.extend(e.poll(s, 100).unwrap().0);
    Ok((tokens, e.receipt(r).unwrap()))
}

#[test]
fn a_model_split_at_any_layer_makes_what_it_makes_whole() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let whole = told(&m, &mut Resident::new(cx)).unwrap();
    assert_eq!(whole.0.len(), 15);
    let pairs = RefCell::new(paired());
    let mut crossings = 0;
    for at in 0..=m.cfg.n_layer + 1 {
        let mut cross = |h: Vec<f32>| {
            crossings += 1;
            crossed(&pairs, &h, false).map_err(|_| IoError::Device)
        };
        let mut split = Split { first: cx, second: cx, at, cross: &mut cross };
        assert_eq!(told(&m, &mut split).unwrap(), whole, "split after layer {at}");
    }
    assert!(m.cfg.n_layer >= 2 && crossings > 15 * m.cfg.n_layer, "{crossings} crossings");
}

#[test]
fn a_link_that_fails_ends_the_pass_with_an_error() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let pairs = RefCell::new(paired());
    let mut harmed = |h: Vec<f32>| crossed(&pairs, &h, true).map_err(|_| IoError::Device);
    let mut split = Split { first: cx, second: cx, at: 1, cross: &mut harmed };
    assert_eq!(told(&m, &mut split).err(), Some(IoError::Device));
    let mut short = |mut h: Vec<f32>| Ok(h.split_off(1));
    let mut split = Split { first: cx, second: cx, at: 1, cross: &mut short };
    assert_eq!(told(&m, &mut split).err(), Some(IoError::Range), "states of another shape");
}
