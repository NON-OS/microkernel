// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The builds the tests weigh and the signed manifests of the test tools.

use super::registry::{entries, Build, Entry};

/// `CoreExec` `IPC` `Memory` `FileSystem`, and `Capability::Debug`.
pub const SANDBOX: u64 = 0x59;
pub const DEBUG: u64 = 1 << 8;
/// `Capability::Network`, which zig-std alone of the test tools holds, for
/// its loopback socket tests (`userland/capsule_zig_std/Capsule.mk`).
pub const NETWORK: u64 = 1 << 2;
pub const NETWORK_TOOLS: [&str; 1] = ["tool.zig-std"];

/// The required caps tool `name` signs: `SANDBOX`, with Network for the
/// tools of `NETWORK_TOOLS`.
pub fn sandbox_of(name: &str) -> u64 {
    if NETWORK_TOOLS.contains(&name) {
        SANDBOX | NETWORK
    } else {
        SANDBOX
    }
}
/// `LocalSign` and `ProcessSpawn`, which cc-test, go-test and rustc-test alone
/// ask, on a development kernel (`tool_capsules/start_caps.rs`).
pub const START: u64 = (1 << 33) | (1 << 44);
pub const START_TOOLS: [&str; 3] = ["tool.cc-test", "tool.go-test", "tool.rustc-test"];

/// The test tools of `dev_tools.rs`, `lang_tests.rs`, `beam_tests.rs` and
/// `compiled_tests.rs`: all but `tool.wasm`, the runtime that runs whatever module
/// it is given.
pub const TEST_TOOLS: [&str; 19] = [
    "tool.test262",
    "tool.libcxx-test",
    "tool.zig-test",
    "tool.zig-std",
    "tool.lua-test",
    "tool.ruby-test",
    "tool.perl-test",
    "tool.php-test",
    "tool.ocaml-test",
    "tool.java-test",
    "tool.erlang-test",
    "tool.cc-test",
    "tool.rustc-test",
    "tool.go-std",
    "tool.go-test",
    "tool.haskell-test",
    "tool.elixir-test",
    "tool.r-test",
    "tool.swift-embedded-test",
];
/// Release tools that asked Debug at their entries before this rule, and the
/// one that asks it through `serial_debug_cap` (`capsule_install` `CLI_CAPS`).
pub const BEFORE: [&str; 2] = ["tool.cpython", "tool.libc-test"];

/// Every feature any registration asks, so each build carries every tool.
fn features(dev: bool) -> Vec<String> {
    let mut f: Vec<String> = entries().into_iter().flat_map(|e| e.features).collect();
    f.retain(|x| dev || x != "nonos-dev-attest");
    f
}

/// The tools a build with every capsule feature registers, with what each
/// asks; `dev` adds nonos-dev-attest, `serial` capsule-serial-debug.
pub fn built(dev: bool, serial: bool) -> Vec<(Entry, u64)> {
    let owned = features(dev);
    let b = Build { features: &owned.iter().map(String::as_str).collect::<Vec<_>>(), serial };
    entries()
        .into_iter()
        .filter(|e| e.built(&b))
        .map(|e| {
            let ask = e.asks(&b);
            (e, ask)
        })
        .collect()
}

/// The required and optional caps the Capsule.mk of tool `name` signs, and
/// the optional caps a development seal adds (`CAPSULE_DEV_OPTIONAL_CAPS`).
pub fn manifest(name: &str) -> (u64, u64, u64) {
    let dir = name.trim_start_matches("tool.").replace('-', "_");
    let path = format!("../../userland/capsule_{dir}/Capsule.mk");
    let mk = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let get = |k: &str| {
        let line = mk.lines().find(|l| l.starts_with(&format!("{k} ")))?;
        let v = line.split(":=").nth(1).unwrap_or("").trim().trim_start_matches("0x");
        Some(u64::from_str_radix(v, 16).unwrap_or_else(|e| panic!("{path}: {k}: {e}")))
    };
    let must = |k: &str| get(k).unwrap_or_else(|| panic!("{path}: {k}"));
    assert!(mk.lines().any(|l| l.replace(' ', "") == "CAPSULE_DEV_ONLY:=1"), "{path}");
    let dev = get("CAPSULE_DEV_OPTIONAL_CAPS").unwrap_or(0);
    (must("CAPSULE_REQUIRED_CAPS"), must("CAPSULE_OPTIONAL_CAPS"), dev)
}

/// Registered by `dev_tools.rs`, `lang_tests.rs`, `beam_tests.rs` or `compiled_tests.rs`.
pub fn dev_list(e: &Entry) -> bool {
    ["dev_tools.rs", "lang_tests.rs", "beam_tests.rs", "compiled_tests.rs"].contains(&e.file)
}
