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

//! The shell's save now, before a lock or Power Off, on the run role's
//! inbox while the guest has never listened: nothing is served, so the input
//! pump reads the inbox, and it answers the save (save_taken.rs) instead of
//! taking it for a focus notice and dropping it, which held the lock and
//! Power Off for their whole wait.

use nonos_capsule_wayland_proofs::client::*;
use nonos_capsule_wayland_proofs::linux::net::serve_one::saves_answered;

const SHELL: u32 = 17;

#[test]
fn a_save_now_taken_by_the_input_pump_is_answered() {
    let mut c = toplevel(6);
    c.events();
    nonos_libc::world::post(SHELL, nonos_serve_wire::save::save_request(1).to_vec());
    c.events();
    assert_eq!(saves_answered(), [SHELL], "the save now was dropped unanswered");
}
