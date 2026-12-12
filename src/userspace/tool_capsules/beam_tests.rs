// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The test programs of the languages that run on the BEAM of
//! userland/nonos_erlang, the emulator on the NONOS C library, that a
//! development image carries and a release image never names. erlang-test,
//! the tests of the emulator itself, stays in `lang_tests.rs`, which is full.

extern crate alloc;
use super::spec::ToolCapsule;
use alloc::vec::Vec;

/// Add the BEAM test programs this build enables, each asking for Debug as a
/// test tool of `dev_tools::push` does.
pub(super) fn push(tools: &mut Vec<ToolCapsule>) {
    tools.extend([
        // elixir-test, Elixir and its ExUnit tests on the BEAM of NONOS (userland/capsule_elixir_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-elixir-test"))]
        tool_capsule!(
            "tool.elixir-test",
            5268,
            "endpoint.tool.elixir-test.reply",
            5269,
            "../../../target/upstream-elixir-test/bin/elixir-test",
            "elixir-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
    ]);
}
