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
//! The tiers: the table is that of abi/engine.toml, every class fits the memory
//! it is chosen at, each machine class gets the expected set, and a set that
//! cannot fit is refused rather than served.

use tide_engine::tiers::{choose, model_mib, Class, Mode, Refusal, CLASSES, RESERVE_MIB};

const ENGINE: &str = include_str!("../../../../abi/engine.toml");

/// The `key = value` lines of one section of abi/engine.toml.
fn section(name: &str) -> Vec<(String, String)> {
    let header = format!("[{name}]");
    let mut inside = false;
    let mut out = Vec::new();
    for raw in ENGINE.lines() {
        let line = raw.split(" #").next().unwrap_or("").trim();
        if line.starts_with('[') {
            inside = line == header;
        } else if let (true, Some((k, v))) = (inside, line.split_once('=')) {
            out.push((k.trim().to_string(), v.trim().trim_matches('"').to_string()));
        }
    }
    out
}

fn value(section: &[(String, String)], key: &str) -> String {
    section.iter().find(|(k, _)| k == key).unwrap_or_else(|| panic!("{key} missing")).1.clone()
}

fn member(m: &tide_engine::tiers::Member) -> String {
    match m.mode {
        Mode::Held => format!("{}:{}:held", m.tier, m.role),
        Mode::Streamed { window_mib } => format!("{}:{}:streamed:{window_mib}", m.tier, m.role),
    }
}

#[test]
fn the_table_is_the_abi() {
    let top = section("tiers_v1");
    let names: Vec<&str> = CLASSES.iter().map(|c| c.name).collect();
    assert_eq!(value(&top, "classes"), names.join(" "));
    assert_eq!(value(&top, "reserve_mib"), RESERVE_MIB.to_string());
    for c in &CLASSES {
        let s = section(&format!("tier_{}", c.name));
        assert_eq!(value(&s, "free_mib"), c.free_mib.to_string(), "{}", c.name);
        assert_eq!(value(&s, "agents"), c.agents.to_string(), "{}", c.name);
        assert_eq!(value(&s, "agents_resident"), c.agents_resident.to_string(), "{}", c.name);
        assert_eq!(value(&s, "kv_mib"), c.kv_mib.to_string(), "{}", c.name);
        let members: Vec<String> = c.members.iter().map(member).collect();
        assert_eq!(value(&s, "members"), members.join(" "), "{}", c.name);
    }
}

#[test]
fn every_class_fits_the_memory_it_is_chosen_at() {
    for w in CLASSES.windows(2) {
        assert!(w[0].free_mib < w[1].free_mib, "smallest first");
        assert!(w[0].agents < w[1].agents, "a larger class serves more agents");
    }
    for c in &CLASSES {
        assert!(
            c.members.iter().all(|m| model_mib(m.tier).is_some()),
            "{}: in the model set",
            c.name
        );
        assert!(c.agents_resident <= c.agents, "{}", c.name);
        let need = c.need_mib().unwrap();
        assert!(need <= c.free_mib, "{}: needs {need} MiB of {}", c.name, c.free_mib);
        assert_eq!(c.fits(c.free_mib), Ok(()));
    }
}

#[test]
fn each_machine_class_gets_its_set() {
    let set =
        |free: u64| -> Vec<&str> { choose(free).unwrap().members.iter().map(|m| m.tier).collect() };
    // What engine.tide finds free at start: 1831 MiB measured on a 4096 MiB
    // machine, the 1.7 GB of the system taken from the larger ones; and just
    // below the next class.
    assert_eq!(set(1831), ["coder-1.5b"]);
    assert_eq!(set(5631), ["coder-1.5b"]);
    assert_eq!(set(5927), ["coder-7b", "r1-qwen-7b"]);
    assert_eq!(set(14119), ["coder-32b", "r1-llama-70b", "coder-0.5b"], "16 GB holds a draft");
    assert_eq!(set(30503), ["coder-32b", "r1-llama-70b", "qwen3-30b-a3b"]);
    assert_eq!(set(63271), ["coder-32b", "qwen3-30b-a3b", "r1-llama-70b"]);
    assert_eq!(
        set(u64::MAX),
        ["coder-32b", "qwen3-30b-a3b", "r1-llama-70b"],
        "the largest class tops out"
    );
    let coder = |free: u64| {
        choose(free).unwrap().members.iter().find(|m| m.role == "coder").map(|m| m.mode)
    };
    assert_eq!(coder(14119), Some(Mode::Streamed { window_mib: 768 }), "16 GB streams the 32B");
    assert_eq!(coder(30503), Some(Mode::Held), "32 GB holds it");
}

#[test]
fn a_set_that_cannot_fit_is_refused() {
    assert_eq!(choose(1699), Err(Refusal::TooSmall { free_mib: 1699, least_mib: 1700 }));
    assert_eq!(choose(0), Err(Refusal::TooSmall { free_mib: 0, least_mib: 1700 }));
    let big: &Class = &CLASSES[4];
    let need = big.need_mib().unwrap();
    assert_eq!(big.fits(16384), Err(Refusal::NoRoom { need_mib: need, free_mib: 16384 }));
    assert_eq!(big.fits(need - 1), Err(Refusal::NoRoom { need_mib: need, free_mib: need - 1 }));
    assert_eq!(big.fits(need), Ok(()));
    let ghost = Class {
        members: &[tide_engine::tiers::Member { tier: "nope", role: "coder", mode: Mode::Held }],
        ..CLASSES[0]
    };
    assert_eq!(ghost.fits(u64::MAX), Err(Refusal::Unknown("nope")));
    assert_eq!(model_mib("coder-32b"), Some(18932), "a split model is its parts together");
}
