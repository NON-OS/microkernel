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

//! The id a pool destroyed while a buffer is made from it moves to is the
//! server's: a client that names it as a new pool is ended, as libwayland
//! ends it, and the kept pool stays the one its buffer reads. Taken, two
//! pools shared one id and the buffer read whichever came first.

use nonos_capsule_wayland_proofs::client::*;

const POOL_DESTROY: u16 = 1;
const OLD: u32 = 21;
const NEW: u32 = 22;

#[test]
fn a_client_cannot_take_the_id_a_kept_pool_moved_to() {
    const KEPT: u32 = 0xFF80_0000;
    let mut c = Client::new();
    c.bind(REGISTRY, &[("wl_shm", 1, SHM)]);
    c.painted(SHM, POOL, OLD, (8, 8), 0xFFFF_0000);
    c.req(POOL, POOL_DESTROY, &[]);
    assert!(c.s.guest.scene.pools.iter().any(|p| p.id == KEPT), "kept under the server's id");
    c.painted(SHM, KEPT, NEW, (8, 8), 0xFF00_00FF);
    c.events();
    assert!(c.s.guest.objects.failed(), "a new id in the server's range ends the client");
    assert_eq!(c.s.guest.scene.pools.iter().filter(|p| p.id == KEPT).count(), 1, "one pool");
}
