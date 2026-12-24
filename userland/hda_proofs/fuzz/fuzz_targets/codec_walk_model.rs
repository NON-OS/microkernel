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

//! What the codec answered, read back from the verbs `walk` sent, and a
//! connection list expanded from those answers on its own.

use crate::constants::{VERB_GET_CONNECT_LIST, VERB_GET_PARAMETER};
use crate::controller::codec::widget::MAX_CONN;
use crate::controller::compose_verb;

/// The answer to the last `cmd` sent: a codec may name its function
/// group's node as a widget too, and a widget's reads come after the
/// group's.
pub fn answer(sent: &[(u32, u32)], cmd: u32) -> Option<u32> {
    sent.iter().rfind(|&&(c, _)| c == cmd).map(|&(_, a)| a)
}

pub fn param(sent: &[(u32, u32)], cad: u8, nid: u8, p: u16) -> Option<u32> {
    answer(sent, compose_verb(cad, nid, VERB_GET_PARAMETER, p))
}

/// A connection list as HDA 1.0a 7.3.3.3 reads it: short or long entries
/// by bit 7 of the length, a set top bit naming every node from the entry
/// before it to this one, a node no verb can name kept as 0.
pub fn expand(sent: &[(u32, u32)], cad: u8, nid: u8, len_param: u32) -> Vec<u8> {
    let long = len_param & 0x80 != 0;
    let (per, bits) = if long { (2u32, 16u32) } else { (4, 8) };
    let mut out = Vec::new();
    let mut prev = None;
    for i in 0..(len_param & 0x7f) {
        let Some(word) =
            answer(sent, compose_verb(cad, nid, VERB_GET_CONNECT_LIST, (i - i % per) as u16))
        else {
            break;
        };
        let e = (word >> ((i % per) * bits)) & ((1 << bits) - 1);
        let node = e & ((1 << (bits - 1)) - 1);
        let named = |v: u32| if v > 0x7f { 0 } else { v as u8 };
        if e >> (bits - 1) != 0 {
            if let Some(p) = prev {
                out.extend((p + 1..=node).map(named));
            }
        } else {
            out.push(named(node));
        }
        prev = Some(node);
    }
    out.truncate(MAX_CONN);
    out
}
