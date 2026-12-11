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

//! `nsh-enrol client-policy`: one signed `nsh-client-policy/1` file for
//! the clients of a fleet (docs/nsh/nsh-v1-client-policy.md). Lists are
//! sorted here, so the order of the flags never matters; a repeat is
//! still refused, by the same check a client runs.

use super::args::Args;
use super::policy_read::{authority, authority_of, host, releases, revoked};
use nsh_attest::policy::file::Contents;
use nsh_enrol::files::{now_ms, read, write_new};
use nsh_enrol::keys::wipe;
use nsh_enrol::{hex, AuthorityKey, Error};

pub fn run(a: &Args) -> Result<(), Error> {
    let authorities = a.all("authority").into_iter().map(authority);
    let mut authorities = authorities.collect::<Result<Vec<_>, _>>()?;
    authorities.sort_by_key(|x| *x.id());
    let mut withdrawn = Vec::new();
    for f in a.all("revoked") {
        withdrawn.extend(revoked(f)?);
    }
    withdrawn.sort_unstable();
    let mut hosts = a.all("host").into_iter().map(host).collect::<Result<Vec<_>, _>>()?;
    hosts.sort_by(|x, y| x.name.cmp(&y.name));
    let mut raw = read(a.one("key")?)?;
    let key = AuthorityKey::from_file(&raw);
    wipe(&mut raw);
    let key = key?;
    let signer = authority_of(&key.public())?;
    let serial = a.one("serial")?.parse().map_err(|_| Error::Value("serial: not a number"))?;
    let releases = releases(a.one("releases")?)?;
    let c = Contents {
        fleet_id: hex::array::<16>(a.one("fleet")?, "fleet")?,
        serial,
        issued_ms: now_ms()?,
        authorities: &authorities,
        releases: &releases,
        revoked: &withdrawn,
        hosts: &hosts,
        signer: &signer,
    };
    let file = nsh_enrol::client_policy(&c, &key)?;
    write_new(a.one("out")?, &file, 0o644)?;
    let id = hex::of(&key.id());
    println!("client policy: serial {serial}, {} hosts, policy key id {id}", hosts.len());
    Ok(())
}
