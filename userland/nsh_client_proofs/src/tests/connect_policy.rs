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

//! `nsh --policy`: the host is dialled at the address the signed file
//! names, with no name lookup; the highest serial opened is kept, and an
//! older file, another signer, a changed byte, an unnamed host or an
//! unreadable kept serial is refused before any connection.

use super::cli_kit::{args, dir, file, hex};
use crate::kit::policy_file::{anchor, signed, user_key_file};
use std::net::TcpListener;
use std::path::Path;

/// `nsh` run against `policy` for `host`, and whether the listener on the
/// file port was dialled.
fn nsh(d: &Path, policy: &[u8], host: &str, pin: [u8; 32], l: &TcpListener) -> (i32, bool) {
    let p = file(d, "policy", policy);
    let key = user_key_file(d);
    let grant = file(d, "grant", &crate::kit::grant::base());
    let state = d.join("state").to_string_lossy().into_owned();
    let pin = hex(&pin);
    let argv = [
        "--policy",
        &p,
        "--anchor",
        &pin,
        "--state",
        &state,
        "--host",
        host,
        "--key",
        &key,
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

fn kept(d: &Path) -> Option<u64> {
    let p = d.join("state").join(format!("{}.serial", hex(&anchor())));
    std::fs::read(p).ok().map(|b| u64::from_le_bytes(b.try_into().expect("8 bytes")))
}

fn listener() -> (TcpListener, u16) {
    let l = TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = l.local_addr().expect("bound").port();
    (l, port)
}

#[test]
fn the_file_address_is_dialled_and_its_serial_kept() {
    let (d, (l, port)) = (dir("policy_dial"), listener());
    let (code, dialled) = nsh(&d, &signed(5, port), "vault.lane", anchor(), &l);
    assert_eq!((code, dialled, kept(&d)), (255, true, Some(5)));
    let (_, dialled) = nsh(&d, &signed(5, port), "VAULT.lane", anchor(), &l);
    assert!(dialled, "the same serial opens again, and the name is lowercased");
}

#[test]
fn an_older_file_is_refused_and_never_dialled() {
    let (d, (l, port)) = (dir("policy_rollback"), listener());
    assert!(nsh(&d, &signed(7, port), "vault.lane", anchor(), &l).1);
    assert_eq!(nsh(&d, &signed(6, port), "vault.lane", anchor(), &l), (255, false));
    assert_eq!(kept(&d), Some(7));
}

#[test]
fn another_signer_an_unnamed_host_or_a_broken_serial_is_refused() {
    let (d, (l, port)) = (dir("policy_refused"), listener());
    let other = crate::kit::keys::stranger().id();
    assert_eq!(nsh(&d, &signed(1, port), "vault.lane", other, &l), (255, false));
    assert_eq!(kept(&d), None, "nothing is kept from a file of another signer");
    assert_eq!(nsh(&d, &signed(1, port), "other.lane", anchor(), &l), (255, false));
    assert_eq!(kept(&d), Some(1), "a genuine file is kept though it names no such host");
    let mut bent = signed(2, port);
    bent[40] ^= 1;
    assert_eq!(nsh(&d, &bent, "vault.lane", anchor(), &l), (255, false));
    assert_eq!(kept(&d), Some(1));
    let p = d.join("state").join(format!("{}.serial", hex(&anchor())));
    std::fs::write(p, [1, 2, 3]).expect("a broken serial");
    assert_eq!(nsh(&d, &signed(1, port), "vault.lane", anchor(), &l), (255, false));
}

#[test]
fn one_way_of_trust_is_named_whole_or_usage_is_refused() {
    let (_tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let base = ["--host", "h", "--key", "k", "--grant", "g"];
    let signed = ["--policy", "p", "--anchor", &"00".repeat(32), "--state", "s"];
    let files = ["--connect", "h:22", "--fleet", &"f1".repeat(16), "--authority", "a"];
    let zeros = "00".repeat(32);
    let files = [&files[..], &["--releases", "r", "--files-sha256", &zeros]].concat();
    assert!(nsh_client::connect::args::parse(&args(&[&base[..], &signed].concat())).is_some());
    assert!(nsh_client::connect::args::parse(&args(&[&base[..], &files].concat())).is_some());
    for cut in [&signed[..4], &files[..6], &[&signed[..], &files[..2]].concat()] {
        let argv = args(&[&base[..], cut].concat());
        assert!(nsh_client::connect::args::parse(&argv).is_none(), "{cut:?}");
    }
    let mix = [&base[..], &signed, &["--revoked-enrol", "x"]].concat();
    assert_eq!(nsh_client::connect::run(&args(&mix), rx, &mut Vec::new()), 2);
}
