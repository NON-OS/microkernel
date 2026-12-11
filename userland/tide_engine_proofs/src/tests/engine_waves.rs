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
//! The receipt of a request is the same alone, beside other sessions, after a
//! the cache of closed session was reused, and through the tide.

use super::engine::{ask, drain, spec, ID};
use super::forward::{open, Open};
use crate::memory::Memory;
use tide_abi::Receipt;
use tide_engine::engine::{Engine, Resident, Runner, Streamed};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_engine::tide::{Hooks, Plan, Tide};

/// The receipt of seed 3 asking [5, 6, 7] for 8 tokens, after `others`
/// sessions were opened, used and closed, beside `beside` busy ones.
fn receipt(m: &Open, runner: &mut dyn Runner, others: usize, beside: usize) -> Receipt {
    let mut e = Engine::new(m.cfg, ID);
    for k in 0..others {
        let s = e.open_session(spec(k as u64)).unwrap();
        e.submit(s, ask(&[k as u32 + 10, 4], 3)).unwrap();
        while e.step(runner, None, 64).unwrap() > 0 {}
        e.close_session(s).unwrap();
    }
    let s = e.open_session(spec(3)).unwrap();
    for k in 0..beside {
        let b = e.open_session(spec(100 + k as u64)).unwrap();
        e.submit(b, ask(&[40, 41, 42, 43, 44][..k + 1], 12)).unwrap();
    }
    let r = e.submit(s, ask(&[5, 6, 7], 8)).unwrap();
    drain(&mut e, runner, &[r]).remove(0)
}

#[test]
fn nothing_but_the_request_changes_its_receipt() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let alone = receipt(&m, &mut Resident::new(cx), 0, 0);
    assert_eq!(receipt(&m, &mut Resident::new(cx), 0, 3), alone, "beside three others");
    assert_eq!(receipt(&m, &mut Resident::new(cx), 2, 1), alone, "in a reused cache slot");
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let tide = Tide {
        pool: &Serial,
        kernels: &SCALAR,
        cfg: &m.cfg,
        refs: &m.refs,
        plan: &plan,
        hooks: Hooks::default(),
    };
    assert_eq!(receipt(&m, &mut Streamed { tide, io: &mut io }, 1, 2), alone, "through the tide");
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(4)).unwrap();
    let r = e.submit(s, ask(&[5, 6, 7], 8)).unwrap();
    assert_ne!(
        drain(&mut e, &mut Resident::new(cx), &[r])[0],
        alone,
        "another seed, another receipt"
    );
}
