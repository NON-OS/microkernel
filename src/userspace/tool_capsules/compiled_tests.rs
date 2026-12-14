// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The test programs of the compiled languages whose compiler runs on the
//! build machine and makes NONOS programs, over the NONOS C library or, for
//! go-std, the Go port, that a development image carries and a release image
//! never names. The second list of `lang_tests.rs`, which is full.

extern crate alloc;
use super::spec::ToolCapsule;
use alloc::vec::Vec;

/// Add the test programs this build enables, each asking for Debug as a
/// test tool of `dev_tools::push` does.
pub(super) fn push(tools: &mut Vec<ToolCapsule>) {
    tools.extend([
        // ocaml-test, the OCaml tests on the NONOS C library (userland/capsule_ocaml_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-ocaml-test"))]
        tool_capsule!(
            "tool.ocaml-test",
            5254,
            "endpoint.tool.ocaml-test.reply",
            5255,
            "../../../target/upstream-ocaml-test/bin/ocaml-test",
            "ocaml-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // go-std, a batch of the Go standard library tests (userland/capsule_go_std).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-std"))]
        tool_capsule!(
            "tool.go-std",
            5266,
            "endpoint.tool.go-std.reply",
            5267,
            "../../../target/upstream-go-std/bin/go-std",
            "go-std",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // haskell-test, GHC testsuite programs on the NONOS C library (userland/capsule_haskell_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-haskell-test"))]
        tool_capsule!(
            "tool.haskell-test",
            5272,
            "endpoint.tool.haskell-test.reply",
            5273,
            "../../../target/upstream-haskell-test/bin/haskell-test",
            "haskell-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // r-test, R and its regression tests on the NONOS C library (userland/capsule_r_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-r-test"))]
        tool_capsule!(
            "tool.r-test",
            5274,
            "endpoint.tool.r-test.reply",
            5275,
            "../../../target/upstream-r-test/bin/r-test",
            "r-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // swift-embedded-test, Embedded Swift tests on the NONOS C library
        // (userland/capsule_swift_embedded_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-swift-embedded-test"))]
        tool_capsule!(
            "tool.swift-embedded-test",
            5276,
            "endpoint.tool.swift-embedded-test.reply",
            5277,
            "../../../target/upstream-swift-embedded-test/bin/swift-embedded-test",
            "swift-embedded-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
    ]);
}
