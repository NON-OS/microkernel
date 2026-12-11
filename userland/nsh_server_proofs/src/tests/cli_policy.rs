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

//! `nsh --policy` against the loopback host: the real client reads one
//! signed client policy naming the host, its authority, its releases and
//! its address, dials that address with no --connect and no name lookup,
//! checks the host as it checks every host, logs in and runs a command.
//! The same command line with a policy signed by another key never logs in.

use super::cli::nsh;
use super::cli_files::{args as loose, files};
use super::loopback_host::serve;
use crate::kit::attest_build::keys::{hybrid, AUTHORITY, POLICY, STRANGER};
use crate::kit::attest_build::policy_file::File;
use crate::kit::host::{built, Kernel, HOST_NAME};
use crate::kit::roles::Table;
use crate::kit::roles_build::grant::GrantB;
use nsh_attest::policy::file::{Addr, Host};
use std::net::TcpListener;
use std::path::Path;

/// The signed policy for the fixture fleet, naming the host at 127.0.0.1:`port`.
fn policy(port: u16, signer: u8) -> Vec<u8> {
    let b = built();
    let host = Host {
        name: std::str::from_utf8(HOST_NAME).expect("name").into(),
        port,
        addrs: vec![Addr::V4([127, 0, 0, 1])],
    };
    let file = File {
        fleet_id: b.fleet,
        serial: 1,
        authorities: vec![hybrid(AUTHORITY).authority()],
        releases: b.releases,
        revoked: b.revoked,
        hosts: vec![host],
        signer,
    };
    file.signed()
}

/// `nsh` arguments with the signed policy in place of every fleet file.
fn signed_args(d: &Path, port: u16, signer: u8) -> Vec<String> {
    std::fs::write(d.join("policy"), policy(port, signer)).expect("the policy");
    let p = |f: &str| d.join(f).to_string_lossy().into_owned();
    let anchor: String =
        hybrid(POLICY).authority().id().iter().map(|x| format!("{x:02x}")).collect();
    let mut a = vec!["--policy".into(), p("policy"), "--anchor".into(), anchor];
    a.extend(["--state".into(), p("state"), "--host".into()]);
    a.push(std::str::from_utf8(HOST_NAME).expect("name").into());
    let l = loose(d, "x");
    for k in ["--key", "--grant", "--records"] {
        let at = l.iter().position(|s| s == k).expect("a loose flag");
        a.extend([k.into(), l[at + 1].clone()]);
    }
    a
}

#[test]
fn nsh_dials_the_address_the_signed_policy_names_and_logs_in() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let host = std::thread::spawn(move || serve(&listener, Kernel::honest(), Table::shipped()));
    let (dir, _) = files("policy", "unused:0", &GrantB::default());
    let args = signed_args(&dir, port, POLICY);
    assert!(!args.iter().any(|a| a == "--connect"));
    let (status, out) = nsh(&args, &[b"echo nsh-policy-$((40+2))\n", b"exit\n"]);
    host.join().expect("the host");
    assert_eq!(status, 0, "{out}");
    assert!(out.contains("nsh-policy-42"), "{out}");
}

#[test]
fn a_policy_from_another_key_never_reaches_the_host() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    listener.set_nonblocking(true).expect("nonblocking");
    let (dir, _) = files("policy-stranger", "unused:0", &GrantB::default());
    let (status, out) = nsh(&signed_args(&dir, port, STRANGER), &[b"echo never\n"]);
    assert_eq!(status, 255);
    assert!(!out.contains("never"));
    assert!(listener.accept().is_err(), "nothing dialled");
}
