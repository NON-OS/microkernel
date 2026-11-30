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
//! A push the writer refuses writes nothing, so a list that carries on past
//! a refused entry, or stops at a full one, still reads back whole. The
//! shell relies on it to leave out an installed name the wire cannot carry
//! without losing the rest of the list.

use super::*;

#[test]
fn a_refused_label_leaves_the_list_whole() {
    let mut out = vec![0u8; LIST_REPLY_MAX];
    let mut w = ListWriter::new(&mut out, 4).unwrap();
    w.push(CALC).unwrap();
    let long = [b'x'; LABEL_MAX + 1];
    let bad = Entry { kind: Kind::Installed, open: false, label: &long };
    assert_eq!(w.push(bad), Err(WireError::Label));
    let ctl = Entry { kind: Kind::Installed, open: false, label: b"evil\x1b[2J" };
    assert_eq!(w.push(ctl), Err(WireError::Label));
    w.push(TERM).unwrap();
    let n = w.finish();
    let r = read_list_reply(&out[..n], None).unwrap();
    assert!(r.entries().eq([CALC, TERM]), "only the entries the writer took");
}

#[test]
fn a_full_list_stops_whole() {
    // Room for the head and two Calculators, not a third.
    let room = 6 + 2 * (3 + CALC.label.len());
    let mut out = vec![0u8; room + 2];
    let mut w = ListWriter::new(&mut out, 4).unwrap();
    w.push(CALC).unwrap();
    w.push(CALC).unwrap();
    assert_eq!(w.push(CALC), Err(WireError::Room));
    let n = w.finish();
    assert_eq!(n, room);
    assert_eq!(read_list_reply(&out[..n], None).unwrap().entries().count(), 2);
}
