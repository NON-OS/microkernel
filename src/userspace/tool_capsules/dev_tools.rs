// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tools a development image carries and a release image never names.

extern crate alloc;
use super::spec::ToolCapsule;
use alloc::vec::Vec;

/// Add the development tools this build enables. Each signed artifact exists
/// only where a development seal signed the dev set, so neither a release
/// build nor a kernel without the feature of the tool names it. Each test
/// tool also asks for the optional Debug its signed manifest offers, through
/// `serial_debug_cap` (zero without capsule-serial-debug), so its SUMMARY
/// reaches the serial log: stdout reaches serial only for a Debug holder
/// (syscall/microkernel/stdout_write.rs). The spawn installs `required |
/// (optional & asked)`; tool.wasm runs any module it is given and asks none.
pub(super) fn push(tools: &mut Vec<ToolCapsule>) {
    tools.extend([
        // agent, `agent "<goal>"` (userland/tool_agent): the sandbox set, and
        // ProcessSpawn alone of the start pair, for MkToolRun of the Linux
        // box its sealed tests run in (linux_box.rs), and Debug on a
        // capsule-serial-debug build, so what it prints reaches the serial
        // line a walk reads. No Network.
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-agent"))]
        tool_capsule!(
            "tool.agent",
            5018,
            "endpoint.tool.agent.reply",
            5019,
            concat!(
                "../../../userland/tool_agent/target/",
                env!("NONOS_USER_TARGET"),
                "/release/agent1"
            ),
            "agent1",
            super::spec::SANDBOX_CAPS
                | super::box_cap::tool_box_cap()
                | crate::capabilities::serial_debug_cap()
        ),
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
            "test262",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // libcxx-test, libc++ std/containers tests (userland/capsule_libcxx_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-libcxx-test"))]
        tool_capsule!(
            "tool.libcxx-test",
            5222,
            "endpoint.tool.libcxx-test.reply",
            5223,
            "../../../target/upstream-libcxx-test/bin/libcxx-test",
            "libcxx-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // zig-test, Zig std over the NONOS C library (userland/capsule_zig_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-test"))]
        tool_capsule!(
            "tool.zig-test",
            5224,
            "endpoint.tool.zig-test.reply",
            5225,
            "../../../target/upstream-zig-test/bin/zig-test",
            "zig-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // zig-std, the Zig std test suite on the NONOS C library (userland/capsule_zig_std).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-std"))]
        tool_capsule!(
            "tool.zig-std",
            5226,
            "endpoint.tool.zig-std.reply",
            5227,
            "../../../target/upstream-zig-std/bin/zig-std",
            "zig-std",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
        // lua-test, the Lua test suite on the NONOS C library (userland/capsule_lua_test).
        #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-lua-test"))]
        tool_capsule!(
            "tool.lua-test",
            5244,
            "endpoint.tool.lua-test.reply",
            5245,
            "../../../target/upstream-lua-test/bin/lua-test",
            "lua-test",
            super::spec::SANDBOX_CAPS | crate::capabilities::serial_debug_cap()
        ),
    ]);
    // ProcessSpawn for the std.popen and os.exec of the suite of QuickJS-ng,
    // which a development seal alone offers in the manifest of test262.
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"))]
    {
        if let Some(test262) = tools.iter_mut().find(|tool| tool.name == "tool.test262") {
            test262.caps |= crate::capabilities::Capability::ProcessSpawn.bit();
        }
    }
    super::lang_tests::push(tools);
    super::beam_tests::push(tools);
    super::compiled_tests::push(tools);
}

/// The development store carries the signed child used by the libc spawn test,
/// and libc-test holds ThreadRedirect there for asynchronous cancellation
/// (ADR 0002); cpython spawns for subprocess and the tests that start a child
/// interpreter. A release image grants none of them.
#[cfg(feature = "nonos-tool-registry")]
pub(super) fn configure_embedded(tools: Vec<ToolCapsule>) -> Vec<ToolCapsule> {
    #[cfg(feature = "nonos-dev-attest")]
    {
        let mut tools = tools;
        if let Some(libc_test) = tools.iter_mut().find(|tool| tool.name == "tool.libc-test") {
            libc_test.caps |= crate::capabilities::Capability::ProcessSpawn.bit()
                | crate::capabilities::Capability::ThreadRedirect.bit();
        }
        if let Some(cpython) = tools.iter_mut().find(|tool| tool.name == "tool.cpython") {
            cpython.caps |= crate::capabilities::Capability::ProcessSpawn.bit();
        }
        tools
    }
    #[cfg(not(feature = "nonos-dev-attest"))]
    tools
}
