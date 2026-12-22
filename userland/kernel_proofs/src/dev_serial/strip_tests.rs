// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The release strip of a tool start (src/userspace/tool_capsules/
//! release_strip.rs), mounted from the kernel under userspace: a release
//! kernel asks neither LocalSign nor ProcessSpawn for any tool, whatever the
//! entry or a later `caps |=` set; a development kernel asks what the entry
//! declares. Every request of the tool tree is formed by it, read from the
//! sources.

use super::world::{built, SANDBOX, START, START_TOOLS};
use crate::userspace::tool_capsules::release_strip::{start_request, strip, RELEASE_STRIPPED};

const LOCAL_SIGN: u64 = 1 << 33;
const PROCESS_SPAWN: u64 = 1 << 44;
const THREAD_REDIRECT: u64 = 1 << 50;
const DIR: &str = "../../src/userspace/tool_capsules";

#[test]
fn the_strip_is_local_sign_and_process_spawn() {
    assert_eq!(RELEASE_STRIPPED, LOCAL_SIGN | PROCESS_SPAWN);
    assert_eq!(RELEASE_STRIPPED, START);
}

#[test]
fn a_release_start_asks_the_entry_without_the_pair() {
    let asked = [u64::MAX, SANDBOX | PROCESS_SPAWN, SANDBOX | LOCAL_SIGN, 0x15D | PROCESS_SPAWN];
    for caps in asked.into_iter().chain([0x15D | PROCESS_SPAWN | THREAD_REDIRECT, 0]) {
        assert_eq!(strip(caps, false), caps & !(LOCAL_SIGN | PROCESS_SPAWN), "{caps:#x}");
        assert_eq!(strip(caps, true), caps, "{caps:#x}");
    }
}

#[test]
fn the_request_of_this_build_follows_its_feature() {
    let dev = cfg!(feature = "nonos-dev-attest");
    assert_eq!(start_request(u64::MAX), strip(u64::MAX, dev));
    assert_eq!(start_request(SANDBOX | START) & START == 0, !dev);
}

/// libc-test and cpython with ProcessSpawn added after their entries, as the
/// development arm of configure_embedded does (dev_tools.rs), and every other entry with the
/// pair added: a release start keeps neither; a development start keeps the
/// pair of the tools of START_TOOLS, whose entries ask it.
#[test]
fn every_registry_entry_starts_without_the_pair_on_a_release_kernel() {
    for serial in [false, true] {
        for (e, ask) in built(false, serial) {
            assert_eq!(strip(ask | START, false) & START, 0, "{}", e.name);
            assert_eq!(strip(ask, false), ask, "{}: a release entry lost a bit", e.name);
        }
        for (e, ask) in built(true, serial) {
            let kept = strip(ask, true) & START == START;
            assert_eq!(kept, START_TOOLS.contains(&e.name.as_str()), "{}", e.name);
        }
    }
}

fn sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("tool_capsules") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            let text: String = std::fs::read_to_string(&path).expect("source");
            out.push((path.display().to_string(), text.split_whitespace().collect()));
        }
    }
}

/// Every `requested_caps` the tool tree names, in any form (a field, a field
/// init shorthand, a binding), is the field of a spawn request formed by
/// start_request: spec.rs and model_fetch/spawn.rs. The MkToolRun bound of
/// a registry entry and of the model fetcher weighs the same request (run.rs).
#[test]
fn every_tool_start_route_asks_through_the_strip() {
    let mut files = Vec::new();
    sources(std::path::Path::new(DIR), &mut files);
    let mut routes = 0;
    for (path, text) in &files {
        for (at, _) in text.match_indices("requested_caps") {
            let rest = text[at + "requested_caps".len()..].strip_prefix(':').unwrap_or("");
            let rest = rest.trim_start_matches("super::");
            assert!(rest.starts_with("release_strip::start_request("), "{path}");
            routes += 1;
        }
    }
    assert_eq!(routes, 2, "spec.rs and model_fetch/spawn.rs");
    let run = files.iter().find(|(p, _)| p.ends_with("/run.rs")).expect("run.rs");
    let bound = "bound::check(tool.manifest,super::release_strip::start_request(tool.caps),name)";
    assert!(run.1.contains(bound), "the MkToolRun bound weighs another request");
    let fetch = "bound::check(super::model_fetch::MANIFEST,super::model_fetch::REQUEST,name)";
    assert!(run.1.contains(fetch), "the model fetcher bound weighs another request");
    let spawn = files.iter().find(|(p, _)| p.ends_with("/model_fetch/spawn.rs")).expect("spawn.rs");
    let request = "constREQUEST:u64=super::super::release_strip::start_request(CAPS);";
    assert!(spawn.1.contains(request), "the model fetcher bound is not the request");
}
