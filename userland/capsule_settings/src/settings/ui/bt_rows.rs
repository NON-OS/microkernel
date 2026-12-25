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

//! One bonded device: the name it gave, made safe to show, or its identity
//! address when it gave none; how it was paired; and, on the right, whether
//! the link runs on it and its battery.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::{Ink, Rect, Row, Scrolled};

use crate::bluetooth::panel::name::shown;
use crate::bluetooth::panel::{addr_text, level_of, made, unreached, Reach};
use crate::settings::state::State;

use super::bytes::as_str;
use super::hover_look::look;
use super::target::Target;
use super::valbuf::ValBuf;

/// The bonded device `index` at `at`, in content coordinates, through the
/// toolkit row; with none, one row says why.
pub fn paint(fb: &mut PaintBuffer, state: &State, index: usize, scroll: u32, at: Rect) {
    let p = &state.bt;
    if p.bond_count == 0 {
        let why = match p.reach {
            Reach::Answered => "None paired. P lets one pair",
            Reach::Unasked => "--",
            reach => unreached(reach),
        };
        Row::new(why).draw(&mut Scrolled::new(fb, scroll), at);
        return;
    }
    let i = index.min(p.bond_count - 1);
    let look = look(state, |t| t == Target::BtDevice(i), p.cursor == i);
    let bond = p.bonds[i];
    let addr = addr_text(&bond.addr);
    let mut v = ValBuf::new();
    if bond.linked {
        v.push_str("Connected");
    }
    if let Some(percent) = level_of(p, i) {
        v.push_str(if bond.linked { ", battery " } else { "Battery " });
        v.push_u32(u32::from(percent));
        v.push_str("%");
    }
    let ink = if bond.linked { Ink::Ok } else { Ink::Muted };
    let name = shown(bond.name.as_bytes());
    let label = name.as_ref().map_or(as_str(&addr), |n| n.as_str());
    let line = Row::new(label).note(made(&bond)).value(v.as_str()).value_ink(ink);
    line.state(look).draw(&mut Scrolled::new(fb, scroll), at);
}
