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

//! The network spawn order: core or legacy stack, both onion transports
//! before the SOCKS front end that resolves them, sockets, `nsh`, proof
//! fetch after the routes it uses, then the lab raw service and probe.

pub(in crate::userspace::init::spawn_plan) fn spawn() {
    super::spawn_core::spawn_core();
    super::spawn_legacy_stack::spawn_legacy_stack();
    /* The time client after whichever stack serves net.udp: net.core
     * registers that name as the split stack does, so it asks the same
     * service either way. */
    super::spawn_ntp::spawn_ntp();
    /* Both onion transports register before the SOCKS front end, which resolves
     * whichever one it is told to use and would otherwise spin on a service that
     * has not appeared yet. */
    super::spawn_nym::spawn_nym();
    super::spawn_anon::spawn_anon();
    super::spawn_sockets::spawn_sockets();
    // After net.nym: the SOCKS front end resolves it at startup and would
    // otherwise spin waiting for a service that has not registered yet.
    super::spawn_socks5::spawn_socks5();
    // nsh.attest first, so nsh.front resolves it; nsh.front needs net.sockets,
    // already up above. Both are no-ops in an image that builds neither in.
    super::spawn_nsh::spawn_nsh_attest();
    super::spawn_nsh::spawn_nsh_front();
    // After the routes it carries proofs over.
    super::spawn_prove_fetch::spawn_prove_fetch();
    super::spawn_raw::spawn_raw();
    super::spawn_raw::spawn_probe();
    super::spawn_records::spawn_records();
}
