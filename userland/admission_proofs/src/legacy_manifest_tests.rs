// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Kernel crypto exports and feature checks after removing an unused verifier.

const APPLICATION: &str = include_str!("../../../src/crypto/application/mod.rs");
const EXPORTS: &str = include_str!("../../../src/crypto/exports/core_exports.rs");
const PROFILE: &str = include_str!("../../../src/profile_guards.rs");

#[test]
fn the_unused_manifest_verifier_has_no_kernel_export() {
    assert!(!APPLICATION.contains("mod nonos_signing;"));
    assert!(!EXPORTS.contains("application::nonos_signing"));
}

#[test]
fn a_kernel_requires_an_ed25519_verifier_feature() {
    assert!(PROFILE.contains(concat!(
        "#[cfg(not(any(feature = \"crypto-ed25519-int\", feature = \"crypto-ed25519-dalek\")))]\n",
        "compile_error!(",
    )));
}
