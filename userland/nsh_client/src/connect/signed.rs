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

//! Opening the signed client policy `nsh --policy` names: refused unless it
//! is signed by the pinned key, is not older than the highest serial kept,
//! and names the host. Its serial is kept before any connection, and the
//! host is dialled at the addresses the file gives, with no name lookup.

use super::serial::{keep, kept};
use super::trust::Trust;
use crate::{HybridKey, Policy};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use nsh_attest::policy::file::{open, Addr};
use std::net::{IpAddr, SocketAddr};

/// What the file gives `nsh`: the policy as the client reads it, as the
/// attestation checks read it, and where the host answers.
pub struct Signed {
    pub policy: Policy,
    pub fleet: nsh_attest::Policy,
    pub addrs: Vec<SocketAddr>,
}

/// The file `trust` names, opened for `host`; `trust` must be `Signed`.
pub fn signed(trust: &Trust, host: &str) -> Result<Signed, String> {
    let Trust::Signed { policy: path, anchor, state } = trust else {
        return Err("no signed client policy".into());
    };
    let file = super::files::read(path)?;
    let o = open(&file, anchor, kept(state, anchor)?)
        .map_err(|e| format!("{path}: refused [{e:?}]"))?;
    keep(state, anchor, o.serial)?;
    let h = o.host(host).ok_or_else(|| format!("{path}: names no host {host}"))?;
    let ip = |a: &Addr| match *a {
        Addr::V4(v) => IpAddr::from(v),
        Addr::V6(v) => IpAddr::from(v),
    };
    let addrs = h.addrs.iter().map(|a| SocketAddr::new(ip(a), h.port)).collect();
    let fleet = o.policy;
    let key = |a: &nsh_attest::Authority| HybridKey { ed: a.ed, ml: a.ml.clone() };
    let policy = Policy {
        fleet_id: *fleet.fleet_id(),
        authorities: fleet.authorities().iter().map(key).collect(),
        revoked: fleet.revoked_all().to_vec(),
    };
    Ok(Signed { policy, fleet, addrs })
}
