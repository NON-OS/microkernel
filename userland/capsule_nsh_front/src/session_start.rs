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


//! A server for one connection: the host keys from nsh.attest, the machine
//! records read now, and the attestation bridge.

use crate::attest::AttestBridge;
use crate::host::HostBridge;
use crate::limits::{HANDSHAKE_MS, IDLE_S, MAX_RECORD};
use crate::marks::Marks;
use crate::relay_said::{Fault, ST_NO_TPM};
use crate::session::Host;
use crate::unready::Unready;
use crate::{clock, records};
use nsh_roles::PolicyError;
use nsh_server::{Config, RoleStore, Server};

/// A server for one connection, or why the host cannot serve anyone now.
pub(crate) fn start(attest_port: u32, marks: &mut Marks) -> Result<Host, Unready<PolicyError>> {
    let signer = HostBridge::fetch(attest_port).map_err(|f| match f {
        Fault::Status(ST_NO_TPM) => Unready::NoTpm,
        _ => Unready::NoAnswer,
    })?;
    let held = records::fetch(attest_port)?;
    let roles = RoleStore::new(held.table, held.anchor, marks.serial(), held.list)
        .map_err(Unready::Table)?;
    if !marks.admit(roles.serial(), roles.issued_ms()) {
        return Err(Unready::Older);
    }
    let cfg = Config {
        enrol: held.enrol,
        handshake_ms: HANDSHAKE_MS,
        idle_s: IDLE_S,
        ckpt_every: 0,
        max_record: MAX_RECORD,
    };
    let kernel = AttestBridge::new(attest_port);
    Server::new(cfg, kernel, signer, roles, clock::now()).map_err(|_| Unready::Enrol)
}
