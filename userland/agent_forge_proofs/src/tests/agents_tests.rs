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

//! The models a run asks when its user names none: the table is that of the ABI,
//! every class fits the memory it is chosen at, and each machine gets the
//! set of its class, or is told why it gets none.

use agent_forge::cli::{agents_for, agents_named, available_mib, AGENTS};
use agent_forge::forge::{Config, ATTEMPTS};
use agent_graph::Unit;
use tide_engine::tiers::{model_mib, CLASSES};

const ENGINE: &str = include_str!("../../../../abi/engine.toml");

/// The value of `key` in the section `name` of abi/engine.toml, if set.
fn value(name: &str, key: &str) -> Option<String> {
    let header = format!("[{name}]");
    let mut inside = false;
    for raw in ENGINE.lines() {
        let line = raw.split(" #").next().unwrap_or("").trim();
        if line.starts_with('[') {
            inside = line == header;
        } else if let (true, Some((k, v))) = (inside, line.split_once('=')) {
            if k.trim() == key {
                return Some(v.trim().trim_matches('"').to_string());
            }
        }
    }
    None
}

#[test]
fn the_table_is_the_abi() {
    let names: Vec<&str> = AGENTS.iter().map(|a| a.class).collect();
    assert_eq!(value("agents_v1", "classes").as_deref(), Some(names.join(" ").as_str()));
    assert_eq!(value("agents_v1", "attempts"), Some(ATTEMPTS.to_string()));
    for a in &AGENTS {
        let section = format!("agents_{}", a.class);
        assert_eq!(value(&section, "roles").as_deref(), Some(a.roles), "{}", a.class);
        assert_eq!(value(&section, "coder_up").as_deref(), a.coder_up, "{}", a.class);
    }
    let cfg = Config::new(["p", "c", "t", "r"].map(String::from));
    assert_eq!(cfg.limit.get(Unit::Attempts), ATTEMPTS, "the limit of the ABI");
}

#[test]
fn every_class_fits_the_memory_it_is_chosen_at() {
    for a in &AGENTS {
        let floor = a.free_mib().unwrap_or_else(|| panic!("{} is no tier", a.class));
        assert!(a.tiers().all(|t| model_mib(t).is_some()), "{}: in the model set", a.class);
        let need = a.need_mib().unwrap_or_else(|| panic!("{}", a.class));
        assert!(need <= floor, "{} needs {need} MiB of {floor}", a.class);
        let largest = a.tiers().filter_map(model_mib).max().unwrap_or_default();
        assert!(need > largest, "{}: the largest model whole, and more", a.class);
    }
    // The 16 GB class holds its two coders one at a time: together they would not fit.
    let both: u64 = AGENTS[2].tiers().filter_map(model_mib).sum();
    assert!(both > AGENTS[2].free_mib().unwrap_or_default());
}

#[test]
fn each_machine_gets_the_set_of_its_class() {
    let set = |free: u64| agents_for(free).map(|a| (a.roles, a.coder_up));
    assert_eq!(set(1831), Ok(("coder-1.5b", None)), "a 4096 MiB machine once the system is up");
    assert_eq!(set(5631), Ok(("coder-1.5b", None)));
    assert_eq!(set(5632), Ok(("coder-7b", None)));
    assert_eq!(set(12799), Ok(("coder-7b", None)));
    assert_eq!(set(12800), Ok(("coder-7b", Some("coder-14b"))));
    assert_eq!(set(27499), Ok(("coder-7b", Some("coder-14b"))));
    assert_eq!(set(27500), Ok(("coder-14b", Some("coder-32b"))), "the 32B coder held whole");
    let largest = CLASSES.last().map_or(0, |c| c.free_mib);
    assert_eq!(set(largest), Ok(("coder-14b", Some("coder-32b"))), "above the last listed class");
    let refused = agents_for(1699).unwrap_err();
    assert!(refused.contains("1699 MiB") && refused.contains("--models"), "{refused}");
    assert_eq!(agents_named("8g").map(|a| a.roles), Ok("coder-7b"));
    assert!(agents_named("12g").unwrap_err().contains("4g, 8g, 16g, 32g"));
}

#[test]
fn free_memory_is_the_available_line_of_meminfo() {
    let meminfo = "MemTotal:       16374740 kB\nMemFree:          412300 kB\n\
        MemAvailable:   13107200 kB\nBuffers:          123456 kB\n";
    assert_eq!(available_mib(meminfo), Some(12800));
    assert_eq!(available_mib("MemTotal: 16374740 kB\n"), None);
    assert_eq!(available_mib("MemAvailable: lots kB\n"), None);
}
