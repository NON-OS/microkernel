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
//! The inference record of a finished request holds the streams its receipt
//! names, re-runs on a fresh engine to the same output (the second request
//! of a session, sampled, at 4-bit width included), and a record whose
//! output was changed, or a request that was not deterministic, fails the
//! check.

use super::engine::{ask, drain, spec, ID};
use super::forward::open;
use tide_abi::{KvBits, Mode, RecordHead};
use tide_engine::engine::{first_divergence, replay, Engine, ReplayError, Resident, Verdict};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

#[test]
fn records_replay() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = || Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    for (bits, mode) in [
        (KvBits::F16, Mode::Deterministic),
        (KvBits::Q4, Mode::Deterministic),
        (KvBits::F16, Mode::Fast),
    ] {
        let mut e = Engine::new(m.cfg, ID);
        let mut run = Resident::new(cx());
        let s = e
            .open_session(tide_engine::engine::SessionSpec { kv_bits: bits, mode, ..spec(9) })
            .unwrap();
        let first = e.submit(s, ask(&[1, 2, 3], 4)).unwrap();
        drain(&mut e, &mut run, &[first]);
        let second = e.submit(s, ask(&[5, 6], 5)).unwrap();
        drain(&mut e, &mut run, &[second]);
        assert_eq!(
            e.record(first).err(),
            Some(tide_abi::errno::ENOENT),
            "the session moved past it"
        );
        let (head, context, output) = e.record(second).unwrap();
        assert_eq!((head.n_context, context.len(), output.len()), (9, 9, 5));
        assert!(head.holds(&context, &output));
        let checked = replay(&mut Resident::new(cx()), m.cfg, &head, &context, &output);
        if mode == Mode::Fast {
            assert_eq!(checked, Err(ReplayError::NotDeterministic));
            continue;
        }
        assert_eq!(checked, Ok(Verdict::Match), "{bits:?}");
        assert_eq!(head.kernel_set, tide_engine::kernels::KERNEL_SET);
        let other_set = RecordHead { kernel_set: head.kernel_set + 1, ..head };
        assert_eq!(
            replay(&mut Resident::new(cx()), m.cfg, &other_set, &context, &output),
            Err(ReplayError::KernelSet(head.kernel_set + 1))
        );
        let mut forged = output.clone();
        forged[2] = (forged[2] + 1) % 64;
        let mut forged_head = head;
        forged_head.receipt.output_sha256 = tide_abi::token_digest(forged.iter().copied());
        assert_eq!(
            replay(&mut Resident::new(cx()), m.cfg, &forged_head, &context, &forged),
            Ok(Verdict::Diverges(2))
        );
        assert_eq!(
            replay(&mut Resident::new(cx()), m.cfg, &head, &context, &forged),
            Err(ReplayError::Streams)
        );
    }
}

/// Every pair of streams over two tokens up to length 4: the first index
/// where they differ, or where the shorter ends, or None when equal.
#[test]
fn first_divergence_on_every_small_pair() {
    let streams: Vec<Vec<u32>> = (0..=4usize)
        .flat_map(|n| (0..1u32 << n).map(move |bits| (0..n).map(|i| bits >> i & 1).collect()))
        .collect();
    for a in &streams {
        for b in &streams {
            let want = (0..a.len().max(b.len())).find(|&i| a.get(i) != b.get(i));
            assert_eq!(first_divergence(a, b), want, "{a:?} {b:?}");
        }
    }
}
