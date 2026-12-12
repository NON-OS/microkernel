// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tools a development image carries and a release image never names.

extern crate alloc;
use super::spec::ToolCapsule;
use alloc::vec::Vec;

/// Add the development tools this build enables. Each signed artifact exists
/// only where a development seal signed the dev set, so neither a release
/// build nor a kernel without the feature of the tool names it.
pub(super) fn push(tools: &mut Vec<ToolCapsule>) {
    tools.extend([
        // wasm, the WebAssembly runtime (userland/nonos_wasm).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-wasm"))]
        tool_capsule!(
            "tool.wasm",
            5218,
            "endpoint.tool.wasm.reply",
            5219,
            "../../../target/upstream-wasm/bin/wasm",
            "wasm"
        ),
        // test262, QuickJS-ng run-test262 (userland/nonos_js/test262).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"))]
        tool_capsule!(
            "tool.test262",
            5220,
            "endpoint.tool.test262.reply",
            5221,
            "../../../target/upstream-test262/bin/test262",
            "test262"
        ),
        // libcxx-test, libc++ std/containers tests (userland/capsule_libcxx_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-libcxx-test"))]
        tool_capsule!(
            "tool.libcxx-test",
            5222,
            "endpoint.tool.libcxx-test.reply",
            5223,
            "../../../target/upstream-libcxx-test/bin/libcxx-test",
            "libcxx-test"
        ),
        // zig-test, Zig std over the NONOS C library (userland/capsule_zig_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-test"))]
        tool_capsule!(
            "tool.zig-test",
            5224,
            "endpoint.tool.zig-test.reply",
            5225,
            "../../../target/upstream-zig-test/bin/zig-test",
            "zig-test"
        ),
        // zig-std, the Zig std test suite on the NONOS C library (userland/capsule_zig_std).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-std"))]
        tool_capsule!(
            "tool.zig-std",
            5226,
            "endpoint.tool.zig-std.reply",
            5227,
            "../../../target/upstream-zig-std/bin/zig-std",
            "zig-std"
        ),
        // lua-test, the Lua test suite on the NONOS C library (userland/capsule_lua_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-lua-test"))]
        tool_capsule!(
            "tool.lua-test",
            5244,
            "endpoint.tool.lua-test.reply",
            5245,
            "../../../target/upstream-lua-test/bin/lua-test",
            "lua-test"
        ),
        // ruby-test, the CRuby tests on the NONOS C library (userland/capsule_ruby_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-ruby-test"))]
        tool_capsule!(
            "tool.ruby-test",
            5248,
            "endpoint.tool.ruby-test.reply",
            5249,
            "../../../target/upstream-ruby-test/bin/ruby-test",
            "ruby-test"
        ),
        // perl-test, the Perl tests on the NONOS C library (userland/capsule_perl_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-perl-test"))]
        tool_capsule!(
            "tool.perl-test",
            5250,
            "endpoint.tool.perl-test.reply",
            5251,
            "../../../target/upstream-perl-test/bin/perl-test",
            "perl-test"
        ),
        // php-test, the PHP tests on the NONOS C library (userland/capsule_php_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-php-test"))]
        tool_capsule!(
            "tool.php-test",
            5252,
            "endpoint.tool.php-test.reply",
            5253,
            "../../../target/upstream-php-test/bin/php-test",
            "php-test"
        ),
    ]);
}

/// The development store carries the signed child used by the libc spawn test,
/// and libc-test holds ThreadRedirect there for asynchronous cancellation
/// (ADR 0002); a release image grants it neither.
#[cfg(feature = "nonos-tool-capsules")]
pub(super) fn configure_embedded(tools: Vec<ToolCapsule>) -> Vec<ToolCapsule> {
    #[cfg(feature = "nonos-dev-attest")]
    {
        let mut tools = tools;
        if let Some(libc_test) = tools.iter_mut().find(|tool| tool.name == "tool.libc-test") {
            libc_test.caps |= crate::capabilities::Capability::ProcessSpawn.bit()
                | crate::capabilities::Capability::ThreadRedirect.bit();
        }
        tools
    }
    #[cfg(not(feature = "nonos-dev-attest"))]
    tools
}
