// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The test programs of the language runtimes on the NONOS C library that a
//! development image carries and a release image never names.

extern crate alloc;
use super::spec::ToolCapsule;
#[cfg(all(
    feature = "nonos-dev-attest",
    any(feature = "nonos-capsule-cc-test", feature = "nonos-capsule-rustc-test")
))]
use super::start_caps::tool_start_caps;
use alloc::vec::Vec;

/// Add the language test programs this build enables, as `dev_tools::push`
/// adds the other development tools, each asking for Debug as a test tool
/// of `dev_tools::push` does.
pub(super) fn push(tools: &mut Vec<ToolCapsule>) {
    tools.extend([
        // ruby-test, the CRuby tests on the NONOS C library (userland/capsule_ruby_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-ruby-test"))]
        tool_capsule!(
            "tool.ruby-test",
            5248,
            "endpoint.tool.ruby-test.reply",
            5249,
            "../../../target/upstream-ruby-test/bin/ruby-test",
            "ruby-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // perl-test, the Perl tests on the NONOS C library (userland/capsule_perl_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-perl-test"))]
        tool_capsule!(
            "tool.perl-test",
            5250,
            "endpoint.tool.perl-test.reply",
            5251,
            "../../../target/upstream-perl-test/bin/perl-test",
            "perl-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // php-test, the PHP tests on the NONOS C library (userland/capsule_php_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-php-test"))]
        tool_capsule!(
            "tool.php-test",
            5252,
            "endpoint.tool.php-test.reply",
            5253,
            "../../../target/upstream-php-test/bin/php-test",
            "php-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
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
        // java-test, the Java runtime on the NONOS C library and its tests
        // (userland/capsule_java_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-java-test"))]
        tool_capsule!(
            "tool.java-test",
            5258,
            "endpoint.tool.java-test.reply",
            5259,
            "../../../target/upstream-java-test/bin/java-test",
            "java-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // erlang-test, the Erlang/OTP tests on the NONOS C library (userland/capsule_erlang_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-erlang-test"))]
        tool_capsule!(
            "tool.erlang-test",
            5256,
            "endpoint.tool.erlang-test.reply",
            5257,
            "../../../target/upstream-erlang-test/bin/erlang-test",
            "erlang-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // cc-test, clang and ld.lld on the NONOS C library (userland/capsule_cc_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"))]
        tool_capsule!(
            "tool.cc-test",
            5262,
            "endpoint.tool.cc-test.reply",
            5263,
            "../../../target/upstream-cc-test/bin/cc-test",
            "cc-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap() | tool_start_caps()
        ),
        // rustc-test, rustc and cargo on the NONOS C library (userland/capsule_rustc_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-rustc-test"))]
        tool_capsule!(
            "tool.rustc-test",
            5264,
            "endpoint.tool.rustc-test.reply",
            5265,
            "../../../target/upstream-rustc-test/bin/rustc-test",
            "rustc-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap() | tool_start_caps()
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
    ]);
}
