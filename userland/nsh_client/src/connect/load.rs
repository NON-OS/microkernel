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

//! What `nsh` reads before it connects: the authorities, withdrawn
//! enrolments and accepted releases of the fleet, and where the host
//! answers, from loose files or one signed client policy; the grant of the
//! user and any escalation grants; and the clock of the client.

use super::args::{self, Trust};
use super::{files, releases, signed};
use crate::{Config, Policy};
use alloc::string::String;
use alloc::vec::Vec;
use std::net::{SocketAddr, ToSocketAddrs};

pub struct Loaded {
    pub cfg: Config,
    pub policy: Policy,
    pub fleet: nsh_attest::Policy,
    pub escalate: Vec<Vec<u8>>,
    /// The addresses to dial, in order.
    pub addrs: Vec<SocketAddr>,
}

type Fleet = (Policy, nsh_attest::Policy, Vec<SocketAddr>);

/// The loose files of `Trust::Files`, each read once and taken only when
/// together they hash to `pin`, and the address resolved.
fn from_files(
    connect: &str,
    fleet: &[u8; 16],
    authorities: &[String],
    releases: &str,
    revoked: &[String],
    pin: &[u8; 32],
) -> Result<Fleet, String> {
    let names: Vec<&str> = authorities
        .iter()
        .map(String::as_str)
        .chain([releases])
        .chain(revoked.iter().map(String::as_str))
        .collect();
    let mut read = files::pinned(&names, pin)?.into_iter();
    let mut next = || read.next().ok_or_else(|| String::from("a trust file went missing"));
    let authorities =
        authorities.iter().map(|f| files::authority_of(f, &next()?)).collect::<Result<_, _>>()?;
    let rel = releases::releases_of(releases, next()?)?;
    let revoked =
        revoked.iter().map(|f| files::revoked_of(f, &next()?)).collect::<Result<Vec<_>, _>>()?;
    let policy = Policy { fleet_id: *fleet, authorities, revoked: revoked.concat() };
    let keys = |p: &Policy| {
        p.authorities.iter().map(|k| nsh_attest::Authority::new(k.ed, k.ml.clone())).collect()
    };
    let fleet = nsh_attest::Policy::new(*fleet, keys(&policy), rel, policy.revoked.clone())
        .map_err(|e| alloc::format!("{releases}: {e:?}"))?;
    let addrs = connect.to_socket_addrs().map_err(|e| alloc::format!("{connect}: {e}"))?;
    Ok((policy, fleet, addrs.collect()))
}

pub fn load(a: &args::Args) -> Result<Loaded, String> {
    let (policy, fleet, addrs) = match &a.trust {
        Trust::Files { connect, fleet, authorities, releases, revoked, pin } => {
            from_files(connect, fleet, authorities, releases, revoked, pin)?
        }
        t @ Trust::Signed { .. } => {
            let s = signed::signed(t, &a.host)?;
            (s.policy, s.fleet, s.addrs)
        }
    };
    let escalate = a.escalate.iter().map(|f| files::read(f)).collect::<Result<Vec<_>, _>>()?;
    let now_ms =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_| "clock")?;
    let cfg = Config {
        host: a.host.as_bytes().to_vec(),
        now_ms: u64::try_from(now_ms.as_millis()).map_err(|_| "clock")?,
        policy: policy.clone(),
        grant: files::read(&a.grant)?,
    };
    Ok(Loaded { cfg, policy, fleet, escalate, addrs })
}
