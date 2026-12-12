// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::eval::eval;
use super::registry::Entry;
use super::world::{built, dev_list, manifest, BEFORE, DEBUG, SANDBOX, TEST_TOOLS};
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
        let (required, optional) = manifest(&e.name);
        assert_eq!((required, optional), (SANDBOX, DEBUG), "{}: manifest", e.name);
        assert!(grant_within_manifest(required, optional, *ask), "{}: the spawn refuses", e.name);
        let want = if e.name == "tool.wasm" { SANDBOX } else { SANDBOX | DEBUG };
        assert_eq!(install_caps(required, optional, *ask), want, "{}", e.name);
    }
}

#[test]
fn a_dev_kernel_without_capsule_serial_debug_installs_no_debug_for_a_test_tool() {
    for (e, ask) in built(true, false).iter().filter(|(e, _)| dev_list(e)) {
        let (required, optional) = manifest(&e.name);
        assert_eq!(install_caps(required, optional, *ask), SANDBOX, "{}", e.name);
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
    assert_eq!(eval("super::spec::SANDBOX_CAPS", true), SANDBOX);
    assert_eq!(eval("crate::capabilities::Capability::Debug.bit()", false), DEBUG);
    assert_eq!(eval("crate::capabilities::serial_debug_cap()|0x1", true), DEBUG | 1);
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
