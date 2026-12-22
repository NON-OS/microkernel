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

//! The input reader of the wayland_session target, the binding of every
//! global, and the argument words a request is made of.

use nonos_capsule_wayland_proofs::client::{to, Client, A, REGISTRY};

/// The input read a byte or a word at a time, zero once it is spent.
pub struct Bytes<'a>(pub &'a [u8]);

impl Bytes<'_> {
    pub fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
    pub fn word(&mut self) -> u32 {
        u32::from_le_bytes([self.byte(), self.byte(), self.byte(), self.byte()])
    }
    pub fn take(&mut self, n: usize) -> &[u8] {
        let (head, rest) = self.0.split_at(n.min(self.0.len()));
        self.0 = rest;
        head
    }
}

/// Every global the registry offers, bound at the version it offers, from
/// id 3 up; the ids the client holds.
pub fn bind_all(c: &mut Client) -> Vec<u32> {
    c.req(1, 1, &[A::U(REGISTRY)]);
    let mut ids = vec![1, REGISTRY];
    for e in to(&c.events(), REGISTRY).into_iter().filter(|e| e.opcode == 0) {
        let len = e.word(1) as usize;
        let iface = String::from_utf8_lossy(&e.body[8..8 + len - 1]).into_owned();
        let version = e.word(2 + len.div_ceil(4));
        let id = 1 + ids.len() as u32;
        c.req(REGISTRY, 0, &[A::U(e.word(0)), A::S(&iface), A::U(version), A::U(id)]);
        ids.push(id);
    }
    c.events();
    ids
}

/// One argument word: a held id, a fresh id, a small int, a size, or any.
pub fn arg(b: &mut Bytes, ids: &mut Vec<u32>, fresh: &mut u32) -> A<'static> {
    match b.byte() % 8 {
        0 | 1 => {
            *fresh += 1;
            ids.push(*fresh);
            A::U(*fresh)
        }
        2 | 3 => A::U(ids[b.byte() as usize % ids.len()]),
        4 => A::I(i32::from(b.byte() as i8)),
        5 => A::I(i32::from(u16::from_le_bytes([b.byte(), b.byte()]))),
        6 => A::S(["text/plain", "", "x", "image/png"][b.byte() as usize % 4]),
        _ => A::U(b.word()),
    }
}
