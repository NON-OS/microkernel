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

//! Signed `nsh-client-policy/1` files for `nsh --policy`, signed by the
//! role key as the fleet policy key, and the files `nsh` reads beside them.

use super::keys::{authority, role, user};
use nsh_attest::policy::file::{encode_body, Addr, Contents, Host};
use nsh_attest::{Authority, Release};
use nsh_crypto::{labelled, Label};
use std::path::Path;

/// The fleet the files name.
pub const FLEET: [u8; 16] = [0xF1; 16];

/// The key id `nsh --anchor` pins: the role key, signing as policy key.
pub fn anchor() -> [u8; 32] {
    role().id()
}

fn release() -> Release {
    let v = |b: u8| [b; 32];
    Release {
        version: "0.9.4".into(),
        pcr8: v(1),
        pcr9: v(2),
        loader: v(3),
        front: v(4),
        network: vec![],
    }
}

/// A file with `serial`, naming `vault.lane` at 127.0.0.1:`port`.
pub fn signed(serial: u64, port: u16) -> Vec<u8> {
    let a = authority();
    let authorities = [Authority::new(a.ed.public, Box::new(a.ml_public))];
    let hosts = [Host { name: "vault.lane".into(), port, addrs: vec![Addr::V4([127, 0, 0, 1])] }];
    let signer = Authority::new(role().ed.public, Box::new(role().ml_public));
    let c = Contents {
        fleet_id: FLEET,
        serial,
        issued_ms: 1_765_000_000_000,
        authorities: &authorities,
        releases: &[release()],
        revoked: &[],
        hosts: &hosts,
        signer: &signer,
    };
    let body = encode_body(&c).expect("counts fit");
    let sig = role().sign(&labelled(Label::ClientPolicy, &body));
    [body, sig].concat()
}

/// The user key file `nsh --key` reads, in nsh-enrol secret file format.
pub fn user_key_file(dir: &Path) -> String {
    let u = user();
    let b = [&b"NSHA\x01\x00\x00\x00"[..], &[0x43; 32], &u.ml_public, u.ml.as_bytes()].concat();
    let p = dir.join("user.key");
    std::fs::write(&p, b).expect("a key file");
    p.to_string_lossy().into_owned()
}
