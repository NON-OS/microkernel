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

//! `nsh --connect`: the loose trust files are read once and taken only when
//! together they hash to `--files-sha256`; a changed byte in any of them,
//! or a wrong pin, is refused before any connection, and the refusal names
//! the digest the files have.

use super::cli_kit::{args, dir, file, hex};
use crate::kit::keys::authority;
use crate::kit::policy_file::user_key_file;
use nonos_hash::Sha256;
use std::net::TcpListener;
use std::path::Path;

/// The digest the files have, as the client defines it: a label, then each
/// file as its length in eight little-endian bytes and its bytes.
fn digest(files: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"nsh-client-files/1\0");
    for f in files {
        h.update(&(f.len() as u64).to_le_bytes());
        h.update(f);
    }
    h.finalize()
}

fn trust_files() -> (Vec<u8>, Vec<u8>) {
    let a = authority();
    let key = [&a.ed.public[..], &a.ml_public[..]].concat();
    let v = |b: u8| hex(&[b; 32]);
    let line = format!("release 0.9.4 {} {} {} {} -\n", v(1), v(2), v(3), v(4));
    (key, line.into_bytes())
}

/// `nsh` in Files mode with `pin`, its exit, whether the listener was
/// dialled, and what it said.
fn nsh(d: &Path, key: &[u8], releases: &[u8], pin: &[u8; 32], l: &TcpListener) -> (i32, bool) {
    let (a, r) = (file(d, "authority", key), file(d, "releases", releases));
    let (user, grant) = (user_key_file(d), file(d, "grant", &crate::kit::grant::base()));
    let connect = format!("127.0.0.1:{}", l.local_addr().expect("bound").port());
    let (fleet, pin) = (hex(&[0xF1; 16]), hex(pin));
    let argv = [
        "--connect",
        &connect,
        "--fleet",
        &fleet,
        "--authority",
        &a,
        "--releases",
        &r,
        "--files-sha256",
        &pin,
        "--host",
        "vault.lane",
        "--key",
        &user,
        "--grant",
        &grant,
        "--handshake",
        "1",
    ];
    let (_tx, rx) = std::sync::mpsc::channel();
    l.set_nonblocking(true).expect("nonblocking");
    let code = nsh_client::connect::run(&args(&argv), rx, &mut Vec::new());
    (code, l.accept().is_ok())
}

#[test]
fn the_files_are_taken_only_under_their_pin() {
    let d = dir("files_pin");
    let l = TcpListener::bind("127.0.0.1:0").expect("a port");
    let (key, releases) = trust_files();
    let pin = digest(&[&key, &releases]);
    assert!(nsh(&d, &key, &releases, &pin, &l).1, "the pinned files are dialled with");
    let mut other = pin;
    other[0] ^= 1;
    assert_eq!(nsh(&d, &key, &releases, &other, &l), (255, false));
    let mut bent = releases.clone();
    bent[8] = b'5';
    assert_eq!(nsh(&d, &key, &bent, &pin, &l), (255, false));
    assert_eq!(nsh(&d, &releases, &key, &digest(&[&releases, &key]), &l), (255, false));
}
