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

//! Signed `nsh-client-policy/1` files: one good file from fixed keys, and
//! the same file with one field changed and signed again.

use nsh_attest::policy::file::{encode_body, Addr, Contents, Host};
use nsh_attest::{Authority, Release};
use nsh_crypto::{labelled, Label};

use super::keys::{hybrid, AUTHORITY, POLICY, STRANGER};
use super::parts::release;

/// What a file holds, owned, so a test changes one field.
pub struct File {
    pub fleet_id: [u8; 16],
    pub serial: u64,
    pub authorities: Vec<Authority>,
    pub releases: Vec<Release>,
    pub revoked: Vec<[u8; 64]>,
    pub hosts: Vec<Host>,
    pub signer: u8,
}

/// A host named `name` on port 22 at 10.0.0.`last`.
pub fn host(name: &str, last: u8) -> Host {
    Host { name: name.into(), port: 22, addrs: vec![Addr::V4([10, 0, 0, last])] }
}

impl File {
    /// Two authorities, one release, two withdrawn enrolments, two hosts.
    pub fn good() -> Self {
        let mut authorities = vec![hybrid(AUTHORITY).authority(), hybrid(STRANGER).authority()];
        authorities.sort_by_key(|a| *a.id());
        File {
            fleet_id: [7; 16],
            serial: 9,
            authorities,
            releases: vec![release()],
            revoked: vec![[1; 64], [2; 64]],
            hosts: vec![host("a.fleet", 1), host("b.fleet", 2)],
            signer: POLICY,
        }
    }

    /// The fields before the signature.
    pub fn body(&self) -> Vec<u8> {
        let signer = hybrid(self.signer).authority();
        let c = Contents {
            fleet_id: self.fleet_id,
            serial: self.serial,
            issued_ms: 1_765_000_000_000,
            authorities: &self.authorities,
            releases: &self.releases,
            revoked: &self.revoked,
            hosts: &self.hosts,
            signer: &signer,
        };
        encode_body(&c).expect("every count fits its field")
    }

    /// The body signed by the key it names.
    pub fn signed(&self) -> Vec<u8> {
        let body = self.body();
        let sig = hybrid(self.signer).sign(&labelled(Label::ClientPolicy, &body));
        [body, sig].concat()
    }
}

/// The key id every client pins: the fleet policy key.
pub fn anchor() -> [u8; 32] {
    *hybrid(POLICY).authority().id()
}
