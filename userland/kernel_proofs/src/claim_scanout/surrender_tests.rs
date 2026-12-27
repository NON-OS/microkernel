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
//! The boot framebuffer is given back to the console when the last claim that
//! covers it ends, so a display driver that claimed the GPU and then failed or
//! exited leaves no dark screen for the rest of the boot.

use super::surrender_rule::gives_back;

const GONE: &str = include_str!("../../../../src/hardware/broker/claim/gone.rs");
const HELD: &str = include_str!("../../../../src/kernel_core/init/framebuffer/held.rs");

#[test]
fn the_last_covering_claim_to_end_gives_the_screen_back() {
    assert!(gives_back(true, 0));
    assert!(!gives_back(true, 1), "another covering claim still holds the scanout");
    assert!(!gives_back(false, 0), "a claim that never covered it changes nothing");
    assert!(!gives_back(false, 2));
}

#[test]
fn removal_counts_what_is_left_and_clears_the_latch() {
    let at = |s: &str| GONE.find(s).unwrap_or_else(|| panic!("no {s}"));
    let removed = at("let gone = claims.remove(at);");
    let left = at("let left = claims.iter().filter(|c| covers(c.device_id)).count();");
    let back = at("let back = gives_back(covers(gone.device_id), left);");
    let clear = at("crate::kernel_core::init::framebuffer::end_surrender();");
    let unlocked = at("drop(claims);");
    assert!(removed < left && left < back && back < clear && clear < unlocked, "under the lock");
    assert!(HELD.contains("pub(crate) fn end_surrender() {\n    GONE.store(false, SeqCst);\n}"));
}
