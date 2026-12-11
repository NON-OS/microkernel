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
//! The engine runs sessions to completion as the ABI says: tokens through
//! poll, the refusals it names, and a receipt that depends on nothing but
//! the request, whatever shares its waves and wherever the weights live.

use super::forward::open;
use tide_abi::{errno, token_digest, EndState, KvBits, Mode, Priority, Receipt};
use tide_engine::engine::{Engine, ModelId, Resident, Runner, SessionSpec, Submission};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_engine::CpuClass;

pub fn spec(seed: u64) -> SessionSpec {
    SessionSpec {
        priority: Priority::Wave,
        mode: Mode::Deterministic,
        seed,
        kv_bits: KvBits::F16,
        prefix: [0; 32],
        draft_k: 0,
    }
}

pub fn ask(input: &[u32], max_new: u32) -> Submission<'_> {
    Submission { input, stop: &[], max_new, temperature_16: 45_000, top_k: 20, top_p_16: 60_000 }
}

pub const ID: ModelId = ModelId { sha256: [7; 32], cpu_class: CpuClass::Scalar, engine_version: 1 };

/// Runs every request to its end and returns the receipts, request order.
pub fn drain(e: &mut Engine, runner: &mut dyn Runner, requests: &[u64]) -> Vec<Receipt> {
    while e.step(runner, None, 64).unwrap() > 0 {}
    requests.iter().map(|r| e.receipt(*r).unwrap()).collect()
}

#[test]
fn a_session_runs_to_its_length_and_polls_its_tokens() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(Ctx {
        pool: &Serial,
        kernels: &SCALAR,
        store: &store,
        cfg: &m.cfg,
        refs: &m.refs,
    });
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(5)).unwrap();
    let r = e.submit(s, ask(&[1, 2, 3], 6)).unwrap();
    assert_eq!(e.submit(s, ask(&[4], 1)), Err(errno::EBUSY));
    let receipt = drain(&mut e, &mut run, &[r]).remove(0);
    let (tokens, id, state, position) = e.poll(s, 100).unwrap();
    assert_eq!((tokens.len(), id, state, position), (6, r, EndState::Length, 3));
    assert_eq!(receipt.output_sha256, token_digest(tokens.iter().copied()));
    assert_eq!(receipt.input_sha256, token_digest([1, 2, 3]));
    assert_eq!((receipt.n_input, receipt.n_output, receipt.start_position), (3, 6, 0));
    assert_eq!(e.poll(s, 100).unwrap().0, Vec::<u32>::new(), "a token is handed out once");
    assert_eq!(e.poll(s, usize::MAX).unwrap().0, Vec::<u32>::new(), "any max is a bound");
    // The next request continues the context, the last token included.
    let r2 = e.submit(s, ask(&[9], 2)).unwrap();
    let again = drain(&mut e, &mut run, &[r2]).remove(0);
    assert_eq!(again.start_position, 9);
    let whole: Vec<u32> = [1, 2, 3].into_iter().chain(tokens).chain([9]).collect();
    assert_eq!(again.input_sha256, token_digest(whole));
}

#[test]
fn refusals() {
    let m = open("qwen3");
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(1)).unwrap();
    assert_eq!(e.submit(99, ask(&[1], 1)), Err(errno::ENOENT));
    assert_eq!(e.submit(s, ask(&[m.cfg.n_vocab as u32], 1)), Err(errno::EINVAL));
    assert_eq!(e.submit(s, ask(&[1], m.cfg.n_ctx as u32)), Err(errno::ERANGE));
    assert_eq!(e.submit(s, ask(&[], 1)), Err(errno::EINVAL), "no token to sample after");
    assert_eq!(e.receipt(42), Err(errno::ENOENT));
    let r = e.submit(s, ask(&[1, 2], 50)).unwrap();
    e.cancel(s).unwrap();
    assert_eq!(e.receipt(r).unwrap().end_state, EndState::Cancelled);
    e.close_session(s).unwrap();
    assert_eq!(e.poll(s, 1).err(), Some(errno::ENOENT));
}

#[test]
fn an_already_cached_prefill_finishes_with_a_receipt() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(Ctx {
        pool: &Serial,
        kernels: &SCALAR,
        store: &store,
        cfg: &m.cfg,
        refs: &m.refs,
    });
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(5)).unwrap();
    let prefill = e.submit(s, ask(&[1, 2, 3], 0)).unwrap();
    assert_eq!(drain(&mut e, &mut run, &[prefill])[0].n_output, 0);
    let before = e.status(0);
    let r = e.submit(s, ask(&[], 0)).unwrap();
    assert_eq!(e.poll(s, 1).unwrap(), (Vec::new(), r, EndState::Length, 3));
    let receipt = e.receipt(r).expect("a finished request carries its receipt");
    assert_eq!(receipt.end_state, EndState::Length);
    assert_eq!(receipt.input_sha256, token_digest([1, 2, 3]));
    assert_eq!((receipt.start_position, receipt.n_input, receipt.n_output), (3, 0, 0));
    assert_eq!((e.status(0).waves, e.status(0).kv_bytes), (before.waves, before.kv_bytes));
}
