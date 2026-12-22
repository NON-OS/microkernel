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

//! `nsh` in Files mode reads its trust files in the order the operator's
//! tool pins them: every authority, the releases, every revoked list; the
//! same files pinned in any other order are refused before any dial.

use super::cli_kit::{args, dir, file, hex};
use crate::kit::keys::authority;
use crate::kit::policy_file::user_key_file;
use nsh_enrol::files_pin;

#[test]
fn nsh_reads_the_files_in_the_order_the_tool_pins() {
    let d = dir("files_run");
    let a = authority();
    let key = [&a.ed.public[..], &a.ml_public[..]].concat();
    let v = |b: u8| hex(&[b; 32]);
    let releases = format!("release 0.9.4 {} {} {} {} -\n", v(1), v(2), v(3), v(4)).into_bytes();
    let revoked = [0x5E; 64];
    let (fa, fr, fv) = (file(&d, "a", &key), file(&d, "r", &releases), file(&d, "v", &revoked));
    let (user, grant) = (user_key_file(&d), file(&d, "grant", &crate::kit::grant::base()));
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    l.set_nonblocking(true).expect("nonblocking");
    let connect = format!("127.0.0.1:{}", l.local_addr().expect("bound").port());
    let dialled = |pin: [u8; 32]| {
        let (fleet, pin) = (hex(&[0xF1; 16]), hex(&pin));
        let argv = [
            "--connect",
            &connect,
            "--fleet",
            &fleet,
            "--authority",
            &fa,
            "--releases",
            &fr,
            "--revoked-enrol",
            &fv,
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
        let _ = nsh_client::connect::run(&args(&argv), rx, &mut Vec::new());
        l.accept().is_ok()
    };
    assert!(dialled(files_pin(&[&key, &releases, &revoked])));
    assert!(!dialled(files_pin(&[&releases, &key, &revoked])));
    assert!(!dialled(files_pin(&[&key, &revoked, &releases])));
}
