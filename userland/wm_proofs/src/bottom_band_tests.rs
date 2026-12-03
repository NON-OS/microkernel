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

//! The band at the foot of the screen: nil until the shell sets one, held
//! only while the pid that set it is the shell, and refused past its bound.
//! The handler is pinned by its text: only the shell's pid may set it.

use crate::bottom_band::{BottomBand, BOTTOM_BAND_MAX};

const HANDLER: &str = include_str!("../../capsule_wm/src/server/handlers/bottom_band.rs");
const DISPATCH: &str = include_str!("../../capsule_wm/src/server/runner/dispatch.rs");
const OPS: &str = include_str!("../../capsule_wm/src/protocol/ops.rs");

#[test]
fn no_band_is_kept_until_the_shell_sets_one() {
    let band = BottomBand::new();
    assert_eq!(band.logical_for(7), 0);
    assert_eq!(band.logical_for(0), 0);
}

#[test]
fn the_band_holds_while_the_shell_that_set_it_runs() {
    let mut band = BottomBand::new();
    assert!(band.set(7, 80));
    assert_eq!(band.logical_for(7), 80);
    // A restarted shell has a new pid; the old one's band goes with it.
    assert_eq!(band.logical_for(9), 0);
    // No shell registered: no band.
    assert_eq!(band.logical_for(0), 0);
}

#[test]
fn zero_clears_the_band_and_a_band_past_the_bound_is_refused() {
    let mut band = BottomBand::new();
    assert!(band.set(7, 80));
    assert!(!band.set(7, BOTTOM_BAND_MAX + 1));
    assert_eq!(band.logical_for(7), 80, "a refused set leaves the band as it was");
    assert!(band.set(7, BOTTOM_BAND_MAX));
    assert_eq!(band.logical_for(7), BOTTOM_BAND_MAX);
    assert!(band.set(7, 0));
    assert_eq!(band, BottomBand::new());
}

#[test]
fn only_the_shell_may_set_the_band() {
    let set = HANDLER.split("pub fn query").next().unwrap();
    assert!(set.contains("let shell = shell_pid();"));
    assert!(set.contains("if sender_pid == 0 || sender_pid != shell {"));
    assert!(set.contains("respond::status(sender_pid, req, E_PERM, tx);"));
}

#[test]
fn the_two_ops_are_routed() {
    assert!(OPS.contains("pub const OP_BOTTOM_BAND_SET: u16 = 0x0011;"));
    assert!(OPS.contains("pub const OP_BOTTOM_BAND: u16 = 0x0012;"));
    assert!(DISPATCH.contains("OP_BOTTOM_BAND_SET => handlers::bottom_band::set("));
    assert!(DISPATCH.contains("OP_BOTTOM_BAND if body.is_empty() => {"));
}
