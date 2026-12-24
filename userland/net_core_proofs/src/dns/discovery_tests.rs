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
//! What net.core's resolver never says: a .onion name to any server, and a
//! No name is asked of the link, only of the server the lease named:
//! net.core sends no multicast DNS, no LLMNR and no NetBIOS name query, so
//! nothing on the local network hears what this machine looks up or what
//! it is called. None of them is built in to be turned on by mistake.

use std::fs;
use std::path::Path;

use super::never_asked::never_asked;
use super::one_reply::{honest, lookup_name, Reply};

fn capsule(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_core");
    fs::read_to_string(root.join(rel)).expect(rel)
}

/// The smoltcp features `manifest` builds with.
fn smoltcp_features(manifest: &str) -> String {
    let at = manifest.find("smoltcp = {").expect("smoltcp");
    let end = at + manifest[at..].find('}').expect("end");
    manifest[at..end].to_string()
}

/* net.core refuses a .local name before any query (privacy_tests), and
 * the socket itself, built as net.core builds it, would send nothing to
 * the link for one even if it were asked. */
#[test]
fn a_local_name_goes_nowhere_on_the_link() {
    for name in ["printer.local", "NAS.LOCAL", "a.b.local."] {
        assert!(never_asked(name), "{name}: net.core asks no server");
        let ended = lookup_name(name, |q| vec![Reply::from_server(q, honest(q))]);
        assert_eq!(ended.elsewhere, 0, "{name}: a frame left for the link");
    }
}

#[test]
fn net_core_is_built_without_multicast_dns() {
    let capsule = smoltcp_features(&capsule("Cargo.toml"));
    assert!(capsule.contains("\"socket-dns\""), "{capsule}");
    assert!(!capsule.contains("mdns"), "{capsule}");
    let here = include_str!("../../Cargo.toml");
    assert!(!smoltcp_features(here).contains("mdns"), "the proofs build as net.core does");
}

/// Every Rust file under `dir`.
fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push((path.display().to_string(), fs::read_to_string(&path).expect("read")));
        }
    }
}

#[test]
fn no_link_name_service_is_spoken() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_core/src"), &mut files);
    assert!(files.len() > 20, "{} files", files.len());
    /* The groups mDNS and LLMNR are sent to, and the names of the three. */
    let spoken = ["224, 0, 0, 251", "224.0.0.251", "224, 0, 0, 252", "224.0.0.252"];
    let named = ["mdns", "llmnr", "netbios"];
    /* Their ports, as whole numbers: mDNS, LLMNR, NetBIOS names, datagrams. */
    let ports = ["5353", "5355", "137", "138"];
    for (path, text) in &files {
        let lower = text.to_ascii_lowercase();
        for s in spoken.iter().chain(&named) {
            assert!(!lower.contains(s), "{path}: {s}");
        }
        for token in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
            assert!(!ports.contains(&token), "{path}: port {token}");
        }
    }
}
