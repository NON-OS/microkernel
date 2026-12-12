// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The MkToolRun bound over a test tool of a development image, which asks the
//! optional Debug its manifest offers (SANDBOX_CAPS | serial_debug_cap(), in
//! tool_capsules/dev_tools.rs, lang_tests.rs, beam_tests.rs and compiled_tests.rs). The
//! Terminal is a launcher and runs it; a caller holding neither Debug nor
//! SpawnWindow is now refused it, where in a kernel without
//! capsule-serial-debug it was run. Refused, never narrowed: the tool never
//! runs without the Debug its entry asks.

use crate::stand_in::{said, world};
use crate::tool_bound::check;

const SANDBOX: u64 = 0x59;
const DEBUG: u64 = 1 << 8;
const WINDOW: u64 = 1 << 24;

/// The manifest every test tool signs: SANDBOX required, Debug optional.
fn manifest() -> Vec<u8> {
    [SANDBOX.to_be_bytes(), DEBUG.to_be_bytes()].concat()
}

#[test]
fn the_terminal_runs_a_test_tool_that_asks_debug() {
    world(Some(3), &[(3, SANDBOX | WINDOW)]);
    assert_eq!(check(&manifest(), SANDBOX | DEBUG, b"tool.perl-test"), Ok(()));
    assert_eq!(said(), "");
}

#[test]
fn a_caller_with_the_sandbox_set_and_debug_runs_it() {
    world(Some(5), &[(5, SANDBOX | DEBUG)]);
    assert_eq!(check(&manifest(), SANDBOX | DEBUG, b"tool.perl-test"), Ok(()));
}

#[test]
fn a_caller_without_debug_or_spawn_window_is_refused_once_debug_is_asked() {
    world(Some(5), &[(5, SANDBOX)]);
    assert_eq!(check(&manifest(), SANDBOX, b"tool.perl-test"), Ok(()), "no Debug asked");
    assert_eq!(said(), "");
    assert_eq!(check(&manifest(), SANDBOX | DEBUG, b"tool.perl-test"), Err(-1));
    assert_eq!(said(), "[CAP-DENY] tool: caller pid=5 tool=tool.perl-test missing caps 0x100\n");
}
