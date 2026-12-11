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
//! A prefix made from what a session already ran stands for the same
//! prompt as one run on purpose: the head a session leaves, the head of a
//! kept prefix, and a head cut inside a shared prefix all answer as the
//! whole prompt does, and the bytes kept are counted once.

use super::engine::{ask, drain, spec, ID};
use super::forward::open;
use tide_abi::{errno, prefix_id, KvBits};
use tide_engine::engine::{Engine, Resident, SessionSpec};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

const HEAD: [u32; 9] = [11, 12, 13, 14, 15, 16, 17, 18, 19];

fn on(prefix: [u8; 32], bits: KvBits) -> SessionSpec {
    SessionSpec { prefix, kv_bits: bits, ..spec(8) }
}

#[test]
fn the_head_a_session_leaves_answers_as_the_whole_prompt() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let ctx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(ctx);
    for bits in [KvBits::F16, KvBits::Q8, KvBits::Q4] {
        let mut e = Engine::new(m.cfg, ID);
        let whole = |tail: &[u32]| HEAD.iter().chain(tail).copied().collect::<Vec<u32>>();
        let first = e.open_session(on([0; 32], bits)).unwrap();
        let asked = e.submit(first, ask(&whole(&[20, 21]), 5)).unwrap();
        assert_eq!(e.keep_prefix(first, 9), Err(errno::EBUSY), "its request still runs");
        drain(&mut e, &mut run, &[asked]);
        assert_eq!(e.keep_prefix(first, 0), Err(errno::EINVAL));
        assert_eq!(e.keep_prefix(first, 99), Err(errno::EINVAL), "more than it ran");
        let id = e.keep_prefix(first, 9).unwrap();
        assert_eq!(id, prefix_id(&ID.sha256, HEAD), "the id of the tokens, however made");
        assert_eq!(e.keep_prefix(first, 9), Err(errno::ENOENT), "keeping closed it");
        let bare = e.open_session(on(id, bits)).unwrap();
        assert_eq!(e.submit(bare, ask(&[], 2)), Err(errno::EINVAL), "every token is cached");
        e.close_session(bare).unwrap();
        // A second prompt on the kept head, the same prompt whole, and a
        // third on a head of five tokens cut from the nine.
        let five = e.head_prefix(&id, bits, 5).unwrap();
        assert_eq!(five, prefix_id(&ID.sha256, HEAD[..5].iter().copied()));
        assert_eq!(e.head_prefix(&id, bits, 10), Err(errno::EINVAL));
        assert_eq!(e.head_prefix(&[5; 32], bits, 1), Err(errno::ENOENT));
        let (a, b, c) = (
            e.open_session(on(id, bits)).unwrap(),
            e.open_session(on([0; 32], bits)).unwrap(),
            e.open_session(on(five, bits)).unwrap(),
        );
        let requests = [
            e.submit(a, ask(&[30, 31], 6)).unwrap(),
            e.submit(b, ask(&whole(&[30, 31]), 6)).unwrap(),
            e.submit(c, ask(&whole(&[30, 31])[5..], 6)).unwrap(),
        ];
        let r = drain(&mut e, &mut run, &requests);
        for (x, prefix) in [(&r[0], id), (&r[2], five)] {
            assert_eq!(
                (x.output_sha256, x.input_sha256, x.prefix),
                (r[1].output_sha256, r[1].input_sha256, prefix),
                "{bits:?}"
            );
        }
        // The second session leaves eleven tokens on the nine it shares; a
        // head of four of those is cut inside the shared nine.
        let eleven = e.keep_prefix(a, 11).unwrap();
        let four = e.head_prefix(&eleven, bits, 4).unwrap();
        let (d, f) =
            (e.open_session(on(four, bits)).unwrap(), e.open_session(on(eleven, bits)).unwrap());
        let more = [
            e.submit(d, ask(&whole(&[30, 31])[4..], 6)).unwrap(),
            e.submit(f, ask(&[40], 4)).unwrap(),
        ];
        let again = drain(&mut e, &mut run, &more);
        assert_eq!(again[0].output_sha256, r[1].output_sha256, "{bits:?}: a head inside a head");
        let g = e.open_session(on([0; 32], bits)).unwrap();
        let last = e.submit(g, ask(&whole(&[30, 31, 40]), 4)).unwrap();
        let whole_last = drain(&mut e, &mut run, &[last]);
        assert_eq!(again[1].output_sha256, whole_last[0].output_sha256, "{bits:?}");
        // A session may keep less than the prefix it was opened on.
        let three = e.keep_prefix(f, 3).unwrap();
        assert_eq!(three, prefix_id(&ID.sha256, HEAD[..3].iter().copied()));
        let h = e.open_session(on(three, bits)).unwrap();
        let short = e.submit(h, ask(&whole(&[30, 31])[3..], 6)).unwrap();
        let cut = drain(&mut e, &mut run, &[short]);
        assert_eq!(cut[0].output_sha256, r[1].output_sha256, "{bits:?}: cut inside its prefix");
    }
}
