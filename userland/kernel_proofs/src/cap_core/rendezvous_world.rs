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

//! The world the endpoint call tests share: a client process C with two
//! threads holding a send copy of the endpoint its server S made.

use super::core_rule::ipc::Msg;
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::{Cap, KIND_ENDPOINT};

pub(super) const C: u32 = 1;
pub(super) const KC: usize = 0xC000;
pub(super) const CT: u32 = 11;
pub(super) const CT2: u32 = 12;
pub(super) const S: u32 = 2;
pub(super) const KS: usize = 0x5000;
pub(super) const ST: u32 = 21;

pub(super) fn msg(w: u64) -> Msg {
    let mut m = Msg::EMPTY;
    m.words[0] = w;
    m.len = 8;
    m
}

/// S made an endpoint at its slot 1; C holds a send copy badged 7 at slot 1.
pub(super) fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, C, KC, CT);
    join(&mut h, C, KC, CT2);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).unwrap();
    h.tables[C as usize].slots[1] = Some(Cap {
        object: id,
        kind: KIND_ENDPOINT,
        class: CLASS_IPC,
        rights: 1,
        badge: 7,
        parent: None,
        born: 0,
    });
    h
}
