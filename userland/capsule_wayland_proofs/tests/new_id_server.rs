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

//! A new id in the server's range (WL_SERVER_ID_START and up), or the null
//! id, is the client's error and ends it, as libwayland ends it, whether a
//! request or a bind gave it. The server's own ids (data offers, kept pools)
//! live there.

use nonos_capsule_wayland_proofs::client::*;

const CREATE_SURFACE: u16 = 0;

fn compositor() -> Client {
    let mut c = Client::new();
    c.bind(REGISTRY, &[("wl_compositor", 6, COMPOSITOR)]);
    c.events();
    c
}

#[test]
fn a_new_id_in_the_server_range_or_null_is_fatal() {
    for id in [0xFF00_0000, 0xFF80_0000, u32::MAX, 0] {
        let mut c = compositor();
        c.req(COMPOSITOR, CREATE_SURFACE, &[A::U(id)]);
        c.events();
        assert!(c.s.guest.objects.failed(), "create_surface with id {id:#x}");
        assert!(c.s.guest.scene.surfaces.iter().all(|s| s.id != id));
    }
    let mut c = Client::new();
    c.bind(REGISTRY, &[("wl_compositor", 6, 0xFF00_0001)]);
    c.events();
    assert!(c.s.guest.objects.failed(), "a bind to a server id");
}

#[test]
fn the_last_client_id_is_still_a_client_id() {
    let mut c = compositor();
    c.req(COMPOSITOR, CREATE_SURFACE, &[A::U(0xFEFF_FFFF)]);
    c.events();
    assert!(!c.s.guest.objects.failed());
}
