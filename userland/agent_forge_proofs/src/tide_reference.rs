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
//! The Tide backend of the forge held to a bare engine: the receipt a
//! prompt gets when its first tokens are put as a prefix and only the rest
//! is asked, the way the backend asks it.

use std::fs;

use agent_forge::engine::{Message, ModelFile, Tide};
use agent_tokens::{chat, Vocab};
use nonos_hash::Sha256;
use tide_abi::{KvBits, Mode, Priority};
use tide_bench::{best, Loaded, Threads};
use tide_engine::engine::{Engine as Core, ModelId, Resident, SessionSpec, Submission};
use tide_engine::forward::Ctx;
use tide_engine::gguf::Gguf;
use tide_engine::model::Resident as Whole;

use crate::scratch::Scratch;
use crate::tiny_vocab::tiny_with_vocab;

/// Tokens each answer may make, and its temperature in thousandths.
pub const MAX: u32 = 6;
pub const HOT: u32 = 900;

/// The tiny model in memory, its vocabulary, and a backend serving it as
/// `tiny`.
pub fn tiny(s: &Scratch) -> (Loaded, Vocab, Tide) {
    let path = s.path().join("tiny.gguf");
    fs::write(&path, tiny_with_vocab(9)).unwrap_or_else(|e| panic!("{e}"));
    let m = Loaded::open(&path).unwrap_or_else(|e| panic!("{e}"));
    let g = Gguf::parse(&m.file).unwrap_or_else(|e| panic!("{e:?}"));
    let v = Vocab::read(&g).unwrap_or_else(|e| panic!("{e:?}"));
    let file = ModelFile { name: "tiny".into(), path, lora: None };
    let t = Tide::new(vec![file], 1).unwrap_or_else(|e| panic!("{e}"));
    (m, v, t)
}

/// The tokens of `messages` as ChatML, and the tokens that stop an answer.
pub fn tokens(v: &Vocab, messages: &[Message]) -> (Vec<u32>, Vec<u32>) {
    let turns: Vec<(&str, &str)> =
        messages.iter().map(|m| (m.speaker.word(), m.text.as_str())).collect();
    chat(v, &turns)
}

/// The receipt of `input` on a bare engine, its first `head` tokens put as
/// a prefix and the rest asked as the backend asks it.
pub fn reference(m: &Loaded, input: &[u32], stop: &[u32], seed: u64, head: usize) -> [u8; 32] {
    let (pool, kernels) = (Threads::new(1).unwrap_or_else(|e| panic!("{e}")), best());
    let store = Whole { file: &m.file };
    let ctx = Ctx { pool: &pool, kernels, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(ctx);
    let mut h = Sha256::new();
    h.update(&m.file);
    let id = ModelId { sha256: h.finalize(), cpu_class: kernels.class, engine_version: 1 };
    let mut core = Core::new(m.cfg, id);
    let prefix = match head {
        0 => [0; 32],
        n => core.put_prefix(&mut run, &input[..n], KvBits::Q8).unwrap_or_else(|e| panic!("{e}")).0,
    };
    let (priority, mode, kv_bits) = (Priority::Wave, Mode::Deterministic, KvBits::Q8);
    let spec = SessionSpec { priority, mode, seed, kv_bits, prefix, draft_k: 0 };
    let s = core.open_session(spec).unwrap_or_else(|e| panic!("{e}"));
    let (temperature_16, top_k, top_p_16) = ((u64::from(HOT) * 65536 / 1000) as u32, 40, 62259);
    let ask =
        Submission { input: &input[head..], stop, max_new: MAX, temperature_16, top_k, top_p_16 };
    let r = core.submit(s, ask).unwrap_or_else(|e| panic!("{e}"));
    while core.step(&mut run, None, 1).unwrap_or_else(|e| panic!("{e:?}")) > 0 {}
    core.receipt(r).unwrap_or_else(|e| panic!("{e}")).digest()
}
