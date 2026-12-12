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

//! A session asleep moves without waking: its image is the one it gives
//! awake, byte for byte, the cache it left in the vault is taken away, and
//! it goes on where it arrives as if it had stayed. A vault that cannot
//! give the cache back leaves the session asleep where it was.

use super::engine::{ask, spec, ID};
use super::forward::{open, Open};
use super::hibernate::Shelf;
use tide_abi::errno;
use tide_engine::engine::{Engine, Resident};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

fn ctx<'a>(m: &'a Open, store: &'a Whole<'a>) -> Ctx<'a> {
    Ctx { pool: &Serial, kernels: &SCALAR, store, cfg: &m.cfg, refs: &m.refs }
}

#[test]
fn a_session_asleep_departs_as_it_would_awake() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let mut run = Resident::new(ctx(&m, &store));
    let (mut awake, mut asleep) = (Engine::new(m.cfg, ID), Engine::new(m.cfg, ID));
    let mut made = Vec::new();
    for e in [&mut awake, &mut asleep] {
        let s = e.open_session(spec(21)).unwrap();
        e.submit(s, ask(&[6, 7, 8], 10)).unwrap();
        e.step(&mut run, None, 4).unwrap();
        e.step(&mut run, None, 4).unwrap();
        made = e.poll(s, 100).unwrap().0;
    }
    let mut stays = Engine::new(m.cfg, ID);
    let s = stays.open_session(spec(21)).unwrap();
    let r = stays.submit(s, ask(&[6, 7, 8], 10)).unwrap();
    while stays.step(&mut run, None, 4).unwrap() > 0 {}
    let stayed = (stays.poll(s, 100).unwrap().0, stays.receipt(r).unwrap());
    let mut shelf = Shelf::default();
    shelf.0.insert(7, vec![1]);
    let image = awake.depart_from(1, usize::MAX, &mut shelf).unwrap();
    assert_eq!(shelf.0.len(), 1, "a session awake leaves the vault as it was");
    asleep.hibernate(1, &mut shelf).unwrap();
    assert_eq!(asleep.depart_from(1, usize::MAX, &mut shelf).unwrap(), image);
    assert_eq!(shelf.0.len(), 1, "its cache is taken out of the vault");
    assert_eq!(asleep.status(0).sessions_alive, 0);
    let mut e = Engine::new(m.cfg, ID);
    let (s, r) = e.arrive(&image).unwrap();
    while e.step(&mut run, None, 4).unwrap() > 0 {}
    made.extend(e.poll(s, 100).unwrap().0);
    assert_eq!((made, e.receipt(r.unwrap()).unwrap()), stayed);
}

#[test]
fn a_vault_that_cannot_give_the_cache_back_leaves_the_session() {
    let m = open("qwen3");
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(22)).unwrap();
    e.hibernate(s, &mut Shelf::default()).unwrap();
    assert_eq!(e.depart_from(s, usize::MAX, &mut Shelf::default()).err(), Some(errno::EIO));
    let mut shelf = Shelf::default();
    shelf.0.insert(s, vec![1]);
    assert_eq!(e.depart_from(s, 1, &mut shelf).err(), Some(errno::E2BIG));
    assert_eq!(shelf.0.len(), 1, "an image past the room takes nothing");
    let status = e.status(0);
    assert_eq!((status.sessions_alive, status.sessions_asleep), (1, 1), "it sleeps where it was");
}
