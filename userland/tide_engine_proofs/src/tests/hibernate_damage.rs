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
//! A damaged hibernation image is refused, and idle sessions are put to
//! sleep before busy ones.

use super::engine::{ask, spec, ID};
use super::forward::open;
use super::hibernate::Shelf;
use tide_abi::errno;
use tide_engine::engine::{Engine, Resident};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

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
