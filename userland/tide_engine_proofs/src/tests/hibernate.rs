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
//! A session that sleeps mid-request and wakes makes the tokens and receipt
//! it would have made awake, at every width and on a shared prefix; while
//! asleep it holds no memory and rides no wave; a damaged image is refused.

use super::engine::{ask, spec, ID};
use super::forward::open;
use std::collections::HashMap;
use tide_abi::{errno, KvBits, Receipt};
use tide_engine::engine::{Engine, Resident, SessionSpec, Vault};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_engine::tide::IoError;

#[derive(Default)]
pub struct Shelf(pub HashMap<u64, Vec<u8>>);

impl Vault for Shelf {
    fn put(&mut self, key: u64, bytes: &[u8]) -> Result<(), IoError> {
        self.0.insert(key, bytes.to_vec());
        Ok(())
    }

    fn take(&mut self, key: u64) -> Result<Vec<u8>, IoError> {
        self.0.remove(&key).ok_or(IoError::Range)
    }
}

/// The receipt of 10 tokens on [6, 7, 8], sleeping after `sleep_after`
/// waves (never when None), at `bits`, on a prefix when `prefixed`.
fn receipt(bits: KvBits, prefixed: bool, sleep_after: Option<usize>) -> Receipt {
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
    let prefix =
        if prefixed { e.put_prefix(&mut run, &[1, 2, 3, 4], bits).unwrap().0 } else { [0; 32] };
    let s = e.open_session(SessionSpec { kv_bits: bits, prefix, ..spec(21) }).unwrap();
    let r = e.submit(s, ask(&[6, 7, 8], 10)).unwrap();
    let mut shelf = Shelf::default();
    for wave in 0.. {
        if Some(wave) == sleep_after {
            let before = e.status(0).kv_bytes;
            e.hibernate(s, &mut shelf).unwrap();
            let st = e.status(0);
            assert_eq!((st.sessions_asleep, st.sessions_active), (1, 0));
            assert!(st.kv_bytes < before, "its memory is given back");
            assert_eq!(e.step(&mut run, None, 4).unwrap(), 0, "a sleeping session rides no wave");
            assert_eq!(e.wake_busy(&mut shelf), Ok(1));
        }
        if e.step(&mut run, None, 4).unwrap() == 0 {
            break;
        }
    }
    e.receipt(r).unwrap()
}

#[test]
fn sleeping_changes_nothing() {
    for bits in [KvBits::F16, KvBits::Q8, KvBits::Q4] {
        for prefixed in [false, true] {
            let awake = receipt(bits, prefixed, None);
            for after in [1, 4] {
                assert_eq!(
                    receipt(bits, prefixed, Some(after)),
                    awake,
                    "{bits:?} prefixed {prefixed} after {after}"
                );
            }
        }
    }
}

#[test]
fn damage_is_refused_and_idle_sessions_sleep_first() {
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
    let ids: Vec<u64> = (0..3).map(|k| e.open_session(spec(k)).unwrap()).collect();
    for (k, s) in ids.iter().enumerate() {
        e.submit(*s, ask(&[9, 9, k as u32], 2 + k as u32)).unwrap();
    }
    while e.step(&mut run, None, 4).unwrap() > 0 {}
    let mut shelf = Shelf::default();
    // Session 0 finished first, so it sleeps first; then session 1.
    assert_eq!(e.make_room(e.status(0).kv_bytes - 1, &mut shelf), Ok(1));
    assert!(shelf.0.contains_key(&ids[0]));
    assert_eq!(e.make_room(0, &mut shelf), Ok(2));
    assert_eq!(e.status(0).kv_bytes, 0);
    shelf.0.get_mut(&ids[1]).unwrap().truncate(40);
    assert_eq!(e.resume(ids[1], &mut shelf), Err(errno::EIO), "a cut image");
    let image = shelf.0.get_mut(&ids[2]).unwrap();
    let middle = image.len() / 2;
    image[middle] ^= 1;
    assert_eq!(e.resume(ids[2], &mut shelf), Err(errno::EIO), "a damaged image");
    assert_eq!(e.resume(ids[0], &mut shelf), Ok(()));
    assert_eq!(e.resume(99, &mut shelf), Err(errno::ENOENT));
}
