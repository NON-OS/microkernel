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

//! The net.sockets of the Go port client (userland/nonos_go, patch 0004,
//! internal/syscall/nonos statusErr) held to abi/services.toml: every
//! status the service sends has the errno the ABI gives it. The port once
//! knew no RX_EMPTY, so a read of an open loopback stream with nothing
//! queued failed as EPROTO, and it read LISTEN status 6 as EACCES.

use std::collections::BTreeMap;

const ABI: &str = include_str!("../../../abi/services.toml");
const GO: &str = include_str!(
    "../../nonos_go/patches/0004-net-sockets-and-names-over-net.sockets-and-net.dns-o.patch"
);

/// `[sockets.status]` codes and their errno, where one errno is given.
fn abi_statuses() -> BTreeMap<u16, String> {
    let table = ABI.split("\n[sockets.status]\n").nth(1).unwrap().split("\n[").next().unwrap();
    let mut out = BTreeMap::new();
    for line in table.lines().filter(|l| l.contains("code =")) {
        let code = line.split("code = ").nth(1).unwrap();
        let code: u16 = code.split([',', ' ']).next().unwrap().parse().unwrap();
        if let Some(e) = line.split("errno = \"").nth(1) {
            out.insert(code, e.split('"').next().unwrap().to_string());
        }
    }
    out
}

/// the answer of statusErr for each status, by the `st` constants' codes; a
/// status it does not name is EPROTO.
fn go_statuses() -> BTreeMap<u16, String> {
    let net = GO.split("+++ b/src/internal/syscall/nonos/net.go").nth(1).unwrap();
    let lines: Vec<&str> = net.lines().map(|l| l.trim_start_matches('+').trim()).collect();
    let code = |name: &str| -> u16 {
        let at = |l: &&&str| l.split('=').next().is_some_and(|n| n.trim() == name);
        lines.iter().find(at).unwrap().split('=').nth(1).unwrap().trim().parse().unwrap()
    };
    let body = lines.iter().skip_while(|l| !l.starts_with("func statusErr(")).skip(1);
    let mut out = BTreeMap::new();
    let mut names: Vec<&str> = Vec::new();
    for l in body.take_while(|l| **l != "return syscall.EPROTO") {
        if let Some(case) = l.strip_prefix("case ") {
            names = case.trim_end_matches(':').split(", ").collect();
        } else if let Some(e) = l.strip_prefix("return syscall.") {
            names.drain(..).for_each(|n| _ = out.insert(code(n), e.to_string()));
        }
    }
    out
}

#[test]
fn the_go_client_reports_each_status_as_the_abi_says() {
    let (abi, go) = (abi_statuses(), go_statuses());
    assert!(abi.len() >= 17 && go.len() >= 11, "both tables read: {abi:?} {go:?}");
    for (code, errno) in abi {
        let got = go.get(&code).map_or("EPROTO", String::as_str);
        assert_eq!(got, errno, "net.sockets status {code}");
    }
    assert!(!go.contains_key(&6), "status 6 is the operation's own");
}

#[test]
fn the_go_client_reads_listens_status_6_as_the_abi_says() {
    let listen = GO.split("func Listen(h uint32) error {").nth(1).unwrap();
    let listen = listen.split("\n+}").next().unwrap();
    assert!(ABI.contains("LISTEN = \"EADDRINUSE\""));
    assert!(listen.contains("statusErr(st, syscall.EADDRINUSE)"), "{listen}");
}
