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
//! The result of a row does not depend on what shares its batch, on how many
//! threads compute it or on the CPU class: the property deterministic
//! waves rest on.

use super::forward::{bits, open};
use tide_bench::Threads;
use tide_engine::forward::{forward, Ctx, Row};
use tide_engine::kernels::{Kernels, SCALAR};
use tide_engine::kv::KvCache;
use tide_engine::model::Resident;
use tide_engine::pool::{Pool, Serial};
use tide_engine::CpuClass;

/// Prefills two sessions, then decodes one step of session 0, alone or in a
/// wave beside session 1, and returns session 0 hidden state.
fn step(pool: &dyn Pool, kernels: &Kernels, beside: bool) -> Vec<u32> {
    let m = open("qwen3");
    let store = Resident { file: &m.file };
    let cx = Ctx { pool, kernels, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut kvs = [KvCache::f16(&m.cfg), KvCache::f16(&m.cfg)];
    let a = [1u32, 2, 3, 4];
    let b = [60u32, 50, 40, 30, 20, 10];
    forward(cx, &(0..4).map(|pos| Row { slot: 0, pos }).collect::<Vec<_>>(), &a, &mut kvs).unwrap();
    forward(cx, &(0..6).map(|pos| Row { slot: 1, pos }).collect::<Vec<_>>(), &b, &mut kvs).unwrap();
    let h = if beside {
        let rows = [Row { slot: 1, pos: 6 }, Row { slot: 0, pos: 4 }];
        forward(cx, &rows, &[7, 8], &mut kvs).unwrap()[m.cfg.n_embd..].to_vec()
    } else {
        forward(cx, &[Row { slot: 0, pos: 4 }], &[8], &mut kvs).unwrap()
    };
    bits(&h)
}

#[test]
fn neighbours_in_a_wave_change_nothing() {
    assert_eq!(step(&Serial, &SCALAR, false), step(&Serial, &SCALAR, true));
}

#[test]
fn thread_count_changes_nothing() {
    let alone = step(&Serial, &SCALAR, true);
    for n in [2, 3, 8] {
        assert_eq!(step(&Threads::new(n).unwrap(), &SCALAR, true), alone, "{n} threads");
    }
}

#[test]
fn cpu_class_changes_nothing() {
    let scalar = step(&Serial, &SCALAR, true);
    for class in CpuClass::ALL {
        if let Some(k) = crate::cpu::table(*class) {
            assert_eq!(step(&Serial, k, true), scalar, "{class:?}");
        }
    }
}
