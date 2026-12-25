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

//! What the anonymous routes reach and keep, held to a list. net.socks5,
//! net.nym and net.anon never ask net.dns: a name a page asked for goes to
//! the exit unresolved, and the network's directories and first hops are
//! reached by the addresses below, so no name leaves in the clear. None of
//! them writes to disk or to the event log: no identity, no directory and
//! no destination is kept past the boot. A new place that does any of it
//! fails the run until it is listed with why.

use std::path::Path;

const CRATES: [&str; 3] = ["capsule_socks5", "capsule_net_nym", "capsule_net_anon"];

/// Each source file of the three capsules, but their own test files, with
/// its code: comments left out.
fn sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for c in CRATES {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(c).join("src");
        walk(&root, c, &mut out);
    }
    assert!(out.len() > 300, "the capsules' source was not found");
    out
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, String)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let here = format!("{rel}/{name}");
        if p.is_dir() {
            walk(&p, &here, out);
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") {
            let code: Vec<String> = std::fs::read_to_string(&p)
                .unwrap()
                .lines()
                .filter(|l| {
                    let t = l.trim_start();
                    !(t.starts_with("//") || t.starts_with("/*") || t.starts_with('*'))
                })
                .map(String::from)
                .collect();
            out.push((here, code.join("\n")));
        }
    }
}

#[test]
fn no_anonymous_route_asks_the_local_resolver() {
    for (rel, code) in sources() {
        for asks in ["net.dns", "DNS_MAGIC", "0x4E44_4E53"] {
            assert!(!code.contains(asks), "{rel} names {asks}: a name would leave in the clear");
        }
    }
}

#[test]
fn no_anonymous_route_keeps_anything_on_disk() {
    for (rel, code) in sources() {
        for keeps in ["vfs::", "write_file", "write_new", "nonos_eventlog", "LogWriter"] {
            assert!(!code.contains(keeps), "{rel} uses {keeps}: something would outlive the boot");
        }
    }
}

#[test]
fn the_only_fixed_addresses_are_the_networks_own_directories_and_first_hops() {
    let listed = [
        ("capsule_net_anon/directory/authority/list.rs", "Tor's directory authorities"),
        ("capsule_net_nym/directory_sync/live.rs", "the Nym API, by address"),
        ("capsule_net_nym/state/bootstrap.rs", "Nym gateways a cold start dials"),
        ("capsule_net_nym/state/bootstrap_mix/table.rs", "Nym mix nodes of a cold start"),
    ];
    let mut seen = Vec::new();
    for (rel, code) in sources() {
        let has = code.split('[').skip(1).any(|part| {
            let inner = part.split(']').next().unwrap_or("");
            let nums: Vec<&str> = inner.split(", ").collect();
            nums.len() == 4
                && nums
                    .iter()
                    .all(|n| !n.is_empty() && n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()))
                && inner != "0, 0, 0, 0"
        });
        if has {
            let rel = rel.replacen("/src", "", 1);
            let known = listed.iter().any(|(f, _)| rel == *f);
            assert!(known, "{rel} names an IPv4 address with nothing to say why");
            seen.push(rel);
        }
    }
    for (f, why) in listed {
        assert!(seen.iter().any(|s| s == f), "{f} ({why}) names no address any more");
    }
}
