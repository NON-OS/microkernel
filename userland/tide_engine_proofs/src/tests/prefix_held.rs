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
//! Positions a kept prefix shares are counted once however many caches
//! read them, and freed only when none does.

use super::engine::{ask, drain, spec, ID};
use super::forward::open;
use tide_abi::{errno, KvBits};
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
fn kept_positions_are_counted_once_and_forgotten_when_none_reads_them() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let ctx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(ctx);
    let bits = KvBits::Q8;
    let mut e = Engine::new(m.cfg, ID);
    let (nine, bytes) = e.put_prefix(&mut run, &HEAD, bits).unwrap();
    assert_eq!(e.status(0).kv_bytes, bytes);
    let five = e.head_prefix(&nine, bits, 5).unwrap();
    assert_eq!(e.status(0).kv_bytes, bytes, "a head holds no position of its own");
    assert_eq!(e.prefix_ids(), [nine, five]);
    let s = e.open_session(on(five, bits)).unwrap();
    assert_eq!(e.forget_prefix(&five), Err(errno::EBUSY), "a session was opened on it");
    e.forget_prefix(&nine).unwrap();
    assert_eq!(e.forget_prefix(&nine), Err(errno::ENOENT));
    assert_eq!(e.open_session(on(nine, bits)), Err(errno::ENOENT));
    assert_eq!(e.status(0).kv_bytes, bytes, "the head still reads the nine");
    let asked = e.submit(s, ask(&[20, 21], 3)).unwrap();
    drain(&mut e, &mut run, &[asked]);
    let seven = e.keep_prefix(s, 7).unwrap();
    assert_eq!(e.status(0).kv_bytes, bytes / 9 * 16, "the nine and a copy of seven");
    e.forget_prefix(&five).unwrap();
    assert_eq!(e.status(0).kv_bytes, bytes / 9 * 7, "the kept seven read nothing else");
    e.forget_prefix(&seven).unwrap();
    assert_eq!(e.status(0).kv_bytes, 0, "nothing reads them now");
    assert!(e.prefix_ids().is_empty());
}
