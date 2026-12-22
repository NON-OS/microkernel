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

//! The link's side of the board for the NBTC target: what a turn of the
//! link may write between two requests, drawn from fuzz bytes, and the
//! part of the board a request that may not change it must leave alone;
//! and the frame a request is sent in.

use crate::link::Answer;
use crate::nbtc::part::{Identity, Level};
use crate::nbtc::who::{SETTINGS, SHELL};
use crate::nbtc::wire::{MAGIC, VERSION};
use crate::nbtc::{Board, Part};
use nonos_bt_bond::{BondRecord, MemoryKeys};
use nonos_bt_hogp::host::Battery;

/// Few identities, so forgetting and linking meet the bonds kept.
pub fn who(x: u8) -> Identity {
    (x & 1, [x >> 1 & 3, 0x11, 0x22, 0x33, 0x44, 0x55])
}

/// One thing the link tells the board, chosen by `op`.
pub fn event(b: &mut Board<MemoryKeys>, op: u8, x: [u8; 4]) {
    let on = |i: usize| x[i] & 1 == 1;
    match op % 8 {
        0 => b.controller = on(0),
        1 => b.state = x[0] % 6,
        2 => b.ready(on(0), on(1), on(2)),
        3 => b.linked(who(x[0]), on(1)),
        4 => b.ended(),
        5 => b.battery(Battery { instance: x[0] % 4, percent: x[1] }),
        6 => b.ask(match x[0] % 4 {
            0 => Part::None,
            1 => Part::Show(u32::from(x[1]) * 3_907),
            2 => Part::Enter,
            _ => Part::Confirm(u32::from(x[1]) * 3_907),
        }),
        _ => {
            let (identity_type, identity) = who(x[0]);
            let record = BondRecord {
                authenticated: on(1),
                identity_type,
                identity,
                ltk: [x[2]; 16],
                irk: on(3).then_some([x[3]; 16]),
                key_size: 16,
            };
            let _ = b.bonds.keep(record);
        }
    }
}

/// What a request may not change unless Settings sent it.
#[derive(PartialEq, Debug)]
pub struct Seen {
    state: (bool, u8, Option<(bool, bool, bool)>, Option<Identity>),
    window: (bool, u64, bool),
    asked: (Part, Option<Answer>),
    levels: Vec<Level>,
    bonds: Vec<Identity>,
}

pub fn seen(b: &Board<MemoryKeys>) -> Seen {
    Seen {
        state: (b.controller, b.state, b.ready, b.current),
        window: (b.scan, b.pair_until, b.drop_link),
        asked: (b.part, b.answer),
        levels: b.levels.clone(),
        bonds: bonds(b),
    }
}

pub fn bonds(b: &Board<MemoryKeys>) -> Vec<Identity> {
    b.bonds.book().bonds().iter().map(|r| (r.identity_type, r.identity)).collect()
}

pub fn frame(op: u16, flags: u16, id: u32, body: &[u8]) -> Vec<u8> {
    let mut f = MAGIC.to_le_bytes().to_vec();
    f.extend([VERSION.to_le_bytes(), op.to_le_bytes(), flags.to_le_bytes(), [0; 2]].concat());
    f.extend([id.to_le_bytes(), (body.len() as u32).to_le_bytes()].concat());
    f.extend_from_slice(body);
    f
}

/// Settings holds its first name as pid 1, the shell its name as pid 2.
pub fn owner_of(name: &[u8]) -> Option<u32> {
    (name == SETTINGS[0]).then_some(1).or((name == SHELL).then_some(2))
}

pub fn word(tx: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(tx[at..at + 4].try_into().unwrap())
}
