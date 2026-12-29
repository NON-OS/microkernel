// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::eval::eval;
use super::registry::Entry;
use super::world::TEST_TOOLS;
use super::world::{built, dev_list, manifest, BEFORE, DEBUG, SANDBOX, START, START_TOOLS};
use super::world::{SPAWN, SPAWN_TOOL};
use crate::proofs::proofs_9::formal_model::caps_bits::{grant_within_manifest, install_caps};

#[test]
fn a_dev_kernel_with_serial_output_installs_debug_for_each_test_tool() {
    let dev: Vec<(Entry, u64)> =
        built(true, true).into_iter().filter(|(e, _)| dev_list(e)).collect();
    let mut names: Vec<&str> = dev.iter().map(|(e, _)| e.name.as_str()).collect();
    names.sort_unstable();
    let mut want = TEST_TOOLS.to_vec();
    want.push("tool.wasm");
    want.sort_unstable();
    assert_eq!(names, want);
    for (e, ask) in &dev {
        let (required, optional, extra) = manifest(&e.name);
        assert_eq!((required, optional), (SANDBOX, DEBUG), "{}: manifest", e.name);
        let optional = optional | extra;
        assert!(grant_within_manifest(required, optional, *ask), "{}: the spawn refuses", e.name);
        let want = if e.name == "tool.wasm" { SANDBOX } else { SANDBOX | DEBUG };
        assert_eq!(install_caps(required, optional, *ask), want | start(&e.name), "{}", e.name);
    }
}

#[test]
fn a_dev_kernel_without_capsule_serial_debug_installs_no_debug_for_a_test_tool() {
    for (e, ask) in built(true, false).iter().filter(|(e, _)| dev_list(e)) {
        let (required, optional, extra) = manifest(&e.name);
        let got = install_caps(required, optional | extra, *ask);
        assert_eq!(got, SANDBOX | start(&e.name), "{}", e.name);
    }
}

/// What a development seal and kernel offer tool `name` past the sandbox and
/// Debug, before the mask of the install words: LocalSign and ProcessSpawn
/// for the tools of START_TOOLS, ProcessSpawn alone for the agent. Only a
/// start by a caller keeps them (security/local_build/sign_mask.rs).
fn start(name: &str) -> u64 {
    if START_TOOLS.contains(&name) {
        START
    } else if name == SPAWN_TOOL {
        SPAWN
    } else {
        0
    }
}

#[test]
fn only_the_start_tools_ask_the_start_bits_and_only_on_a_dev_kernel() {
    for serial in [false, true] {
        let mut asked: Vec<String> = built(true, serial)
            .into_iter()
            .filter(|(e, a)| a & START != 0 && e.name != SPAWN_TOOL)
            .map(|(e, a)| {
                assert_eq!(a & START, START, "{}: one bit alone", e.name);
                e.name
            })
            .collect();
        asked.sort_unstable();
        assert_eq!(asked, START_TOOLS, "serial {serial}");
        let agent = built(true, serial).into_iter().find(|(e, _)| e.name == SPAWN_TOOL);
        assert_eq!(agent.map(|(_, a)| a & START), Some(SPAWN), "the agent starts, signs nothing");
        assert!(built(false, serial).iter().all(|(_, a)| a & START == 0), "a release ask");
        for name in START_TOOLS {
            assert_eq!(manifest(name).2, START, "{name}: the development seal offers both");
        }
        assert_eq!(manifest(SPAWN_TOOL).2, SPAWN, "the development seal offers one");
    }
}

#[test]
fn a_release_kernel_registers_no_test_tool_and_asks_no_new_debug() {
    for serial in [false, true] {
        let release = built(false, serial);
        assert!(release.len() >= 10, "the registry read {} tools", release.len());
        assert!(release.iter().all(|(e, _)| !dev_list(e)), "a dev entry in a release kernel");
        let mut debug: Vec<&str> =
            release.iter().filter(|(_, a)| a & DEBUG != 0).map(|(e, _)| e.name.as_str()).collect();
        debug.sort_unstable();
        let mut before = BEFORE.to_vec();
        if serial {
            before.push("tool.install");
        }
        before.sort_unstable();
        assert_eq!(debug, before, "serial {serial}");
    }
}

#[test]
fn a_dev_kernel_asks_nothing_new_for_any_other_tool() {
    for serial in [false, true] {
        let release = built(false, serial);
        let dev = built(true, serial);
        for (e, ask) in dev.iter().filter(|(e, _)| !TEST_TOOLS.contains(&e.name.as_str())) {
            let base = release.iter().find(|(r, _)| r.name == e.name).map_or(SANDBOX, |(_, a)| *a);
            assert_eq!(*ask, base, "{}: serial {serial}", e.name);
        }
    }
}

#[test]
fn the_reader_reads_the_bits_of_the_kernel() {
    assert_eq!(eval("super::spec::SANDBOX_CAPS", true, true), SANDBOX);
    assert_eq!(eval("crate::capabilities::Capability::Debug.bit()", false, false), DEBUG);
    assert_eq!(eval("crate::capabilities::serial_debug_cap()|0x1", true, false), DEBUG | 1);
    assert_eq!(eval("tool_start_caps()", false, true), START);
}

#[test]
#[should_panic(expected = "tool_start_caps on a kernel without nonos-dev-attest")]
fn tool_start_caps_is_not_in_a_release_kernel() {
    eval("tool_start_caps()", true, false);
}

#[test]
fn serial_debug_cap_is_debug_with_capsule_serial_debug_and_zero_without() {
    let src = std::fs::read_to_string("../../src/capabilities/serial_debug.rs").expect("source");
    let src: String = src.split_whitespace().collect();
    assert!(src.contains(
        "#[cfg(not(feature=\"capsule-serial-debug\"))]pub(crate)constfnserial_debug_cap()->u64{0}"
    ));
    assert!(src.contains("#[cfg(feature=\"capsule-serial-debug\")]pub(crate)constfnserial_debug_cap()->u64{Capability::Debug.bit()}"));
}
