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

//! The release set: the quote binds it, and the entries sent must give it.
//! It names the capsule images alone, so pids, caps, order and copies do
//! not move it, and the firmware entry (pid 0) is not in it.

use nsh_attest::steps::set_of;
use nsh_attest::Refusal;

use super::{passes, refused};
use crate::build::parts::entry;
use crate::build::Spec;

#[test]
fn a_bound_set_the_entries_do_not_give_is_refused() {
    assert_eq!(refused(Spec { set: Some([0x33; 32]), ..Spec::default() }), Refusal::Registry);
}

#[test]
fn a_set_changed_after_the_quote_is_refused() {
    assert_eq!(refused(Spec { doc: |p| p.set[5] ^= 1, ..Spec::default() }), Refusal::Binding);
}

#[test]
fn order_pids_caps_and_copies_do_not_move_it() {
    let a = [entry(0, [0xF1; 32], 0), entry(4, [0xA0; 32], 1), entry(9, [0x0B; 32], 2)].concat();
    let b = [entry(7, [0x0B; 32], 8), entry(0, [0xF1; 32], 0), entry(3, [0xA0; 32], 0)].concat();
    let c = [a.clone(), entry(11, [0xA0; 32], 5).to_vec()].concat();
    assert_eq!(set_of(&a), set_of(&b));
    assert_eq!(set_of(&a), set_of(&c));
}

#[test]
fn any_measurement_moves_it_but_the_firmware_entry_does_not() {
    let base = [entry(0, [0xF1; 32], 0), entry(4, [0xA0; 32], 1)];
    let mut m = [0xA0; 32];
    m[31] ^= 1;
    assert_ne!(set_of(&base.concat()), set_of(&[base[0], entry(4, m, 1)].concat()));
    let fw = [entry(0, [0xF2; 32], 0), base[1]];
    assert_eq!(set_of(&base.concat()), set_of(&fw.concat()));
    assert_ne!(set_of(&base.concat()), set_of(&base[..1].concat()));
}

#[test]
fn reordered_entries_with_a_matching_set_pass() {
    let mut s = Spec::default();
    s.entries.reverse();
    passes(s);
}
