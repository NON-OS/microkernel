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
//! The City holds Network for its Agora, and the kernel does not confine a
//! the sends of capsule to one service: Network lets it send to any network
//! service. What keeps the City to net.nym is its code, so this holds the
//! code to it. Every crate the City is built from, followed through
//! the path dependencies of the capsule_city, may name no network service but
//! net.nym. The names are the kernel registry of services.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const REGISTRY: &str = include_str!("../../../../src/services/registry/system_names.txt");

fn network_services() -> BTreeSet<&'static str> {
    REGISTRY.lines().map(str::trim).filter(|n| n.starts_with("net.")).collect()
}

/// The crate at `dir` and every crate it reaches by a path dependency.
fn crates(dir: PathBuf, seen: &mut BTreeSet<PathBuf>) {
    let dir = dir.canonicalize().expect("a crate directory that exists");
    if !seen.insert(dir.clone()) {
        return;
    }
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).expect("its Cargo.toml");
    for line in manifest.lines().filter(|l| !l.trim_start().starts_with('#')) {
        if let Some(at) = line.find("path = \"") {
            let rest = &line[at + 8..];
            let rel = &rest[..rest.find('"').expect("a closed path")];
            if !rel.ends_with(".rs") {
                crates(dir.join(rel), seen);
            }
        }
    }
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a source directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn the_city_names_no_network_service_but_net_nym() {
    let services = network_services();
    assert!(services.contains("net.nym") && services.contains("net.tcp"), "the registry read");
    let mut seen = BTreeSet::new();
    crates(PathBuf::from("../capsule_city"), &mut seen);
    assert!(seen.iter().any(|c| c.ends_with("city_agora")), "the Agora is among them");
    let mut named = BTreeSet::new();
    for krate in &seen {
        let mut files = Vec::new();
        sources(&krate.join("src"), &mut files);
        for file in files {
            let text = fs::read_to_string(&file).expect("a source file");
            for service in &services {
                if text.contains(&format!("\"{service}\"")) {
                    named.insert((*service, file.display().to_string()));
                }
            }
        }
    }
    let others: Vec<_> = named.iter().filter(|(s, _)| *s != "net.nym").collect();
    assert!(others.is_empty(), "the City names another network service: {others:?}");
    assert!(named.iter().any(|(s, _)| *s == "net.nym"), "the Agora's line names net.nym");
}
