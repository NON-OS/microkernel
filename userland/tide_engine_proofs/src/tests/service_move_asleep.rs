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

//! depart over engine.tide of a session asleep: it moves without waking,
//! its cache taken out of the vault of the host, and the session that
//! arrives makes the tokens and the receipt it makes when it stays.

use super::forward::open;
use super::service_move::{finished, started};
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{Arrive, Arrived, Body, Handle, Image, Op, Reader};
use tide_engine::service::Service;

#[test]
fn a_session_asleep_moved_as_bytes_answers_as_where_it_stayed() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let (mut stays, _, sess) = started(&mut h, 0);
    let stayed = finished(&mut stays, &mut h, sess, 1 << 40 | 1);
    let (mut a, _, sess) = started(&mut h, 2);
    assert_eq!(call(&mut a, &mut h, Op::Hibernate, &Handle { id: sess }, &[]).0, 0);
    assert_eq!(h.shelf.0.len(), 1, "its cache is in the vault");
    let (st, body) = call(&mut a, &mut h, Op::Depart, &Handle { id: sess }, &[]);
    assert_eq!(st, 0, "a session asleep departs");
    assert!(h.shelf.0.is_empty(), "its cache is taken out of the vault");
    let image: Image = get(&body);
    let words: Vec<u32> =
        Reader::new(&body[Image::SIZE..]).tokens(image.n_words).unwrap().iter().collect();
    let mut b = Service::default();
    let model = open_model(&mut b, &mut h, kept[0].sha256);
    let arrive = Arrive { model, n_bytes: image.n_bytes, n_words: image.n_words };
    let (st, body) = call(&mut b, &mut h, Op::Arrive, &arrive, &[&words]);
    assert_eq!(st, 0);
    let arrived: Arrived = get(&body);
    assert_eq!(finished(&mut b, &mut h, arrived.session, arrived.request), stayed);
}
