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

/*
 * What the review says of the mode, the network, the route and what may
 * run.
 * Install keeps no answers on the disk this boot came from: they reach the
 * vfs in memory, and the installer carries them to the disk it writes.
 */

use crate::state::Context;

use super::mode;

/// The mode, and what it means for these answers.
pub fn mode_line(ctx: &Context) -> (&'static [u8], &'static [u8]) {
    match (mode::keeps(ctx), ctx.install_boot) {
        (false, true) => (b"Amnesic", b"Installs nothing. Answers last until power off."),
        (false, false) => (b"Amnesic", b"Kept until power off, then setup runs again."),
        (true, _) => (b"Install", b"Kept only on the disk the installer writes."),
    }
}

/// How the Wi-Fi network joined is kept: in the store of the disk this boot
/// came from, which the installer does not carry to the one it writes.
pub fn net_line(ctx: &Context) -> &'static [u8] {
    match (ctx.net.joined.is_some(), ctx.net.remembers() && mode::keeps(ctx)) {
        (false, _) => b"",
        (true, true) if ctx.net.kept => {
            b"Remembered on this boot's disk, not on the one installed."
        }
        (true, true) => b"Will be remembered on this boot's disk, not on the one installed.",
        (true, false) => b"For this boot only.",
    }
}

pub fn route_line(ctx: &Context) -> &'static [u8] {
    match crate::render::screens::route::route(ctx.route_sel) {
        nonos_policy_proto::route::TOR => b"Tor",
        nonos_policy_proto::route::DIRECT => b"Direct: sites see the address of this computer",
        _ => b"Nym mixnet",
    }
}

/// Whether a lock screen passphrase was chosen, never how long it is, with
/// none chosen the desktop asking for one when it starts. An install sets
/// none here: the system it writes asks, and the mode's line says where.
pub fn lock_line(ctx: &Context) -> Option<&'static [u8]> {
    match (mode::keeps(ctx), ctx.lock.stage) {
        (true, _) => None,
        (false, crate::lock::Stage::Chosen) => Some(b"Lock screen passphrase chosen"),
        (false, _) => Some(b"No lock screen passphrase: the desktop asks for one"),
    }
}

/// Named here too, since finishing is what grants or revokes it.
pub fn local_line(ctx: &Context) -> &'static [u8] {
    match (ctx.local_sel, mode::keeps(ctx)) {
        (1, true) => b"May run",
        (1, false) => b"May run, this boot",
        _ => b"Only N\xD8NOS software runs",
    }
}
