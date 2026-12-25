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

//! The outputs showing a picture on a safe mode, a bit each, as their
//! STATE says: set and cleared by the output's own answer only, an
//! unanswered poll leaving it; output 0 lost and dark has its driver's size
//! followed, and on a safe mode a size asked before may be asked again.
//! OUTPUT_SAFE answers the shell alone.

use nonos_gfx_wire::body::state::{LOST, SAFE_MODE, SCANNING_OUT};
use nonos_gfx_wire::State;

use crate::display::safe_rule::{dark, dark_safe, mark};

fn st(flags: u32) -> State {
    State { flags, ..State::default() }
}

#[test]
fn each_output_sets_and_clears_its_own_bit() {
    let m = mark(0, 0, Some(&st(SCANNING_OUT | LOST | SAFE_MODE)));
    let m = mark(m, 2, Some(&st(SCANNING_OUT | SAFE_MODE)));
    assert_eq!(m, 0b101);
    assert_eq!(mark(m, 0, Some(&st(LOST | SAFE_MODE))), 0b100, "dark: nothing to tell");
    assert_eq!(mark(m, 2, None), 0b101, "no answer leaves it");
    assert_eq!(mark(m, 2, Some(&st(SCANNING_OUT))), 0b001, "its own answer clears it");
    assert_eq!(mark(m, 1, Some(&st(SCANNING_OUT))), 0b101, "another's leaves it");
    assert_eq!(mark(m, 40, Some(&st(SAFE_MODE))), m, "an output past the word changes nothing");
}

#[test]
fn only_lost_and_dark_is_dark() {
    assert!(dark(Some(&st(LOST))));
    assert!(dark(Some(&st(LOST | SAFE_MODE))));
    assert!(!dark(Some(&st(LOST | SCANNING_OUT))), "put back already");
    assert!(!dark(Some(&st(0))), "pulled: nothing to light");
    assert!(!dark(None));
}

#[test]
fn only_dark_on_a_safe_mode_asks_again() {
    assert!(dark_safe(Some(&st(LOST | SAFE_MODE))));
    assert!(!dark_safe(Some(&st(LOST))), "its own EDID: asked once");
    assert!(!dark_safe(Some(&st(SCANNING_OUT | SAFE_MODE))), "lit already");
    assert!(!dark_safe(None));
}

#[test]
fn a_dark_output_zero_has_its_size_followed_and_only_the_shell_is_told() {
    let poll = include_str!("../../../../compositor/src/setup/poll.rs");
    assert!(poll.contains("let resized = same.filter(|_| dark(state.as_ref()));"));
    assert!(poll.contains("if dark_safe(state.as_ref()) {\n        ctx.resize.asked = None;"));
    let src = include_str!("../../../../compositor/src/server/handlers/output_safe.rs");
    assert!(src.contains("if !super::shell_only::from_shell(sender) {"));
    let ops = include_str!("../../../../compositor/src/protocol/ops.rs");
    assert!(ops.contains("pub const OP_OUTPUT_SAFE: u16 = 0x0026;"));
}
