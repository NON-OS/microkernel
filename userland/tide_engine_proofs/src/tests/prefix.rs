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
//! A session opened on a shared prefix makes the tokens a session that ran
//! the whole prompt itself makes, at every KV width, holding only its own
//! positions; the prefix is run once and kept once.

use super::engine::{ask, spec, ID};
use super::forward::open;
use tide_abi::{errno, prefix_id, KvBits, Receipt};
use tide_engine::engine::{Engine, Resident};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvFormat;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

const PREFIX: [u32; 9] = [11, 12, 13, 14, 15, 16, 17, 18, 19];

#[test]
fn a_prefix_is_the_prompt_it_stands_for() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(Ctx {
        pool: &Serial,
        kernels: &SCALAR,
        store: &store,
        cfg: &m.cfg,
        refs: &m.refs,
    });
    for bits in [KvBits::F16, KvBits::Q8, KvBits::Q4] {
        let mut e = Engine::new(m.cfg, ID);
        let (id, kept) = e.put_prefix(&mut run, &PREFIX, bits).unwrap();
        assert_eq!(id, prefix_id(&ID.sha256, PREFIX));
        assert_eq!(
            e.put_prefix(&mut run, &PREFIX, bits).unwrap(),
            (id, kept),
            "the same tokens are one prefix"
        );
        let other = if bits == KvBits::F16 { KvBits::Q8 } else { KvBits::F16 };
        let at_other = tide_engine::engine::SessionSpec { prefix: id, kv_bits: other, ..spec(8) };
        assert_eq!(e.open_session(at_other), Err(errno::EINVAL), "not kept at that width yet");
        assert_eq!(e.put_prefix(&mut run, &PREFIX, other).unwrap().0, id, "one id at every width");
        let s = e.open_session(at_other).unwrap();
        e.close_session(s).unwrap();
        let shared: Vec<u64> = (0..2)
            .map(|_| {
                e.open_session(tide_engine::engine::SessionSpec {
                    prefix: id,
                    kv_bits: bits,
                    ..spec(8)
                })
                .unwrap()
            })
            .collect();
        let whole =
            e.open_session(tide_engine::engine::SessionSpec { kv_bits: bits, ..spec(8) }).unwrap();
        let mut asked = Vec::new();
        for s in &shared {
            asked.push(e.submit(*s, ask(&[20, 21], 6)).unwrap());
        }
        let full: Vec<u32> = PREFIX.iter().copied().chain([20, 21]).collect();
        asked.push(e.submit(whole, ask(&full, 6)).unwrap());
        while e.step(&mut run, None, 8).unwrap() > 0 {}
        let r: Vec<Receipt> = asked.iter().map(|id| e.receipt(*id).unwrap()).collect();
        for x in &r[..2] {
            assert_eq!(
                (x.output_sha256, x.input_sha256),
                (r[2].output_sha256, r[2].input_sha256),
                "{bits:?}"
            );
            assert_eq!((x.prefix, x.kv_bits), (id, bits));
        }
        // Each cache holds every position but the last token made: the
        // the 9 once of prefix, each shared session its own 7, the whole one 16.
        let f = KvFormat::new(bits, m.cfg.kv_dim(), m.cfg.head_dim).unwrap();
        let per_position = m.cfg.n_layer * (f.keys().row_bytes() + f.row_bytes());
        let g = KvFormat::new(other, m.cfg.kv_dim(), m.cfg.head_dim).unwrap();
        let other_prefix = 9 * m.cfg.n_layer * (g.keys().row_bytes() + g.row_bytes());
        assert_eq!(
            e.status(0).kv_bytes as usize,
            (9 + 7 + 7 + 16) * per_position + other_prefix,
            "{bits:?}: shared positions kept once a width"
        );
        assert_eq!(
            e.open_session(tide_engine::engine::SessionSpec { prefix: [5; 32], ..spec(1) }),
            Err(errno::ENOENT)
        );
    }
}
