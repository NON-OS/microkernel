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

//! The Nym side asks no resolver and sends no datagram in the clear: a name
//! for the mixnet goes to the exit as text (`tunnel_tests`), and neither
//! net.socks5 nor net.nym can reach net.dns or net.udp at all, as net.anon
//! cannot on the Tor side.

use std::fs;
use std::path::{Path, PathBuf};

/// Every Rust source file under `dir`.
fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("the source tree") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            out.extend(sources(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out
}

#[test]
fn neither_nym_capsule_can_ask_a_resolver_or_send_a_clear_datagram() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for capsule in ["capsule_socks5", "capsule_net_nym", "capsule_net_anon"] {
        let files = sources(&root.join(capsule).join("src"));
        assert!(files.len() > 10, "{capsule}: its sources");
        for file in files {
            let text = fs::read_to_string(&file).expect("readable");
            for service in ["\"net.dns\"", "\"net.udp\""] {
                assert!(!text.contains(service), "{} names {service}", file.display());
            }
        }
    }
}
