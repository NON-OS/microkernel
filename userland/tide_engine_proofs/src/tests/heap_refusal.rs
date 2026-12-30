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
//! A heap that refuses: the allocator of these tests (tide_bench) gives no
//! block larger than the limit a test sets on its own thread, as the heap
//! of engine.tide, held to its class, refuses a block it has no room for. An allocation a
//! request sizes is asked for with a call that can fail, so the engine
//! refuses that request and lives on, where an allocation that cannot fail
//! would end the process.

use super::engine::{ask, spec, ID};
use super::forward::open;
use super::hibernate::Shelf;
use tide_abi::errno;
use tide_bench::refusing;
use tide_engine::engine::{Engine, Resident, Vault};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_engine::tide::IoError;

/// A session the heap has no room to put to sleep is refused with ENOMEM
/// and stays awake, its cache whole: it rides on and makes the tokens it
/// would have made.
#[test]
fn a_session_the_heap_cannot_put_to_sleep_stays_awake_and_whole() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let made = |sleep: bool| {
        let mut e = Engine::new(m.cfg, ID);
        let s = e.open_session(spec(31)).unwrap();
        let r = e.submit(s, ask(&[6, 7, 8], 8)).unwrap();
        let mut shelf = Shelf::default();
        for wave in 0.. {
            if sleep && wave == 2 {
                let kv = e.status(0).kv_bytes as usize;
                assert_eq!(refusing(kv, || e.hibernate(s, &mut shelf)), Err(errno::ENOMEM));
                let st = e.status(0);
                assert_eq!(st.sessions_asleep, 0, "refused, it stays awake");
                assert_eq!(st.kv_bytes as usize, kv, "and its cache as it was");
                assert!(shelf.0.is_empty(), "nothing half put away");
            }
            if e.step(&mut Resident::new(cx), None, 4).unwrap() == 0 {
                break;
            }
        }
        e.receipt(r).unwrap()
    };
    assert_eq!(made(true), made(false));
}

/// A sleeping session the heap has no room to wake is refused with ENOMEM
/// and stays asleep, its image kept in the vault: woken when there is
/// room, it makes the tokens it would have made.
#[test]
fn a_session_the_heap_cannot_wake_stays_asleep_and_kept() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let made = |sleep: bool| {
        let mut e = Engine::new(m.cfg, ID);
        let s = e.open_session(spec(31)).unwrap();
        let r = e.submit(s, ask(&[6, 7, 8], 8)).unwrap();
        let mut shelf = Shelf::default();
        for wave in 0.. {
            if sleep && wave == 2 {
                let kv = e.status(0).kv_bytes as usize;
                e.hibernate(s, &mut shelf).unwrap();
                let layer = kv / (4 * m.cfg.n_layer);
                assert_eq!(refusing(layer, || e.resume(s, &mut shelf)), Err(errno::ENOMEM));
                assert_eq!(e.status(0).sessions_asleep, 1, "refused, it sleeps on");
                assert_eq!(shelf.0.len(), 1, "its image still kept");
                e.resume(s, &mut shelf).unwrap();
                assert_eq!(e.status(0).kv_bytes as usize, kv, "and wakes whole");
            }
            if e.step(&mut Resident::new(cx), None, 4).unwrap() == 0 {
                break;
            }
        }
        e.receipt(r).unwrap()
    };
    assert_eq!(made(true), made(false));
}

/// A vault whose next read was made before the heap was held: the image
/// is in hand, so it is the rows of the woken cache the heap refuses.
struct Read {
    shelf: Shelf,
    next: Option<Vec<u8>>,
}

impl Vault for Read {
    fn put(&mut self, key: u64, bytes: &[u8]) -> Result<(), IoError> {
        self.shelf.put(key, bytes)
    }

    fn read(&mut self, _: u64) -> Result<Vec<u8>, IoError> {
        self.next.take().ok_or(IoError::Range)
    }

    fn remove(&mut self, key: u64) -> Result<(), IoError> {
        self.shelf.remove(key)
    }
}

/// A sleeping session whose image was read but whose rows the heap has no
/// room for is refused with ENOMEM and stays asleep, its image kept.
#[test]
fn a_session_whose_rows_the_heap_cannot_hold_stays_asleep_and_kept() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let made = |sleep: bool| {
        let mut e = Engine::new(m.cfg, ID);
        let s = e.open_session(spec(31)).unwrap();
        let r = e.submit(s, ask(&[6, 7, 8], 8)).unwrap();
        let mut v = Read { shelf: Shelf::default(), next: None };
        for wave in 0.. {
            if sleep && wave == 2 {
                let kv = e.status(0).kv_bytes as usize;
                e.hibernate(s, &mut v).unwrap();
                v.next = v.shelf.0.get(&s).cloned();
                let layer = kv / (4 * m.cfg.n_layer);
                assert_eq!(refusing(layer, || e.resume(s, &mut v)), Err(errno::ENOMEM));
                assert_eq!(e.status(0).sessions_asleep, 1, "refused, it sleeps on");
                assert_eq!(v.shelf.0.len(), 1, "its image still kept");
                v.next = v.shelf.0.get(&s).cloned();
                e.resume(s, &mut v).unwrap();
                assert_eq!(e.status(0).kv_bytes as usize, kv, "and wakes whole");
                assert!(v.shelf.0.is_empty(), "its image removed once awake");
            }
            if e.step(&mut Resident::new(cx), None, 4).unwrap() == 0 {
                break;
            }
        }
        e.receipt(r).unwrap()
    };
    assert_eq!(made(true), made(false));
}
