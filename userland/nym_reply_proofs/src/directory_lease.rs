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

//! net.nym's check for a DHCP lease before a directory fetch, as the capsule
//! ships it, against the shim's clock and services: with no lease it refuses
//! at once, so the capsule's loop goes on answering its clients and the
//! directory backoff spaces the next try, and with one bound it goes on.

#[path = "../../capsule_net_nym/src/directory_sync/lease.rs"]
mod lease;

use lease::lease_held;

const NO_LEASE: u16 = 25;

fn status(state: u8) -> Vec<u8> {
    let mut r = vec![0u8; 20 + 22];
    r[0..4].copy_from_slice(&0x4E44_4843u32.to_le_bytes());
    r[4..6].copy_from_slice(&1u16.to_le_bytes());
    r[6..8].copy_from_slice(&3u16.to_le_bytes());
    r[16..20].copy_from_slice(&22u32.to_le_bytes());
    r[20] = state;
    r
}

#[test]
fn with_no_lease_the_fetch_is_refused_at_once() {
    let _s = nonos_libc::serial();
    nonos_libc::set_service(b"net.dhcp.client", 31, 32);
    nonos_libc::set_responder(|_, _| status(1));
    let start = nonos_libc::mk_uptime_ms();
    assert!(lease_held() == Err(NO_LEASE));
    assert!(nonos_libc::mk_uptime_ms() - start < 1_000, "net.nym went on answering");
}

#[test]
fn with_a_lease_bound_the_fetch_goes_on() {
    let _s = nonos_libc::serial();
    nonos_libc::set_service(b"net.dhcp.client", 31, 32);
    nonos_libc::set_responder(|_, _| status(3));
    assert!(lease_held().is_ok());
}
