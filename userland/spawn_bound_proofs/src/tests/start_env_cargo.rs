// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The environment cargo gives a build script, as rustc-test starts one,
//! fits the rule of a start (`process/core/start_env.rs`) with room: the
//! names and value lengths of the ripgrep 15.2.0 build script, measured on
//! a host build with the pinned lock and the guest paths put in, then the
//! features and `links` metadata of a larger crate.

use crate::start_env::{StartEnv, ENV_BYTES_MAX, ENV_VARS_MAX};

/// Name and value length of each variable of the measured script.
const MEASURED: &[(&str, usize)] = &[
    ("CARGO", 20),
    ("CARGO_CFG_FEATURE", 0),
    ("CARGO_CFG_PANIC", 6),
    ("CARGO_CFG_TARGET_ABI", 0),
    ("CARGO_CFG_TARGET_ARCH", 6),
    ("CARGO_CFG_TARGET_ENDIAN", 6),
    ("CARGO_CFG_TARGET_ENV", 0),
    ("CARGO_CFG_TARGET_FAMILY", 4),
    ("CARGO_CFG_TARGET_FEATURE", 13),
    ("CARGO_CFG_TARGET_HAS_ATOMIC", 14),
    ("CARGO_CFG_TARGET_HAS_ATOMIC_PRIMITIVE_ALIGNMENT", 14),
    ("CARGO_CFG_TARGET_OS", 5),
    ("CARGO_CFG_TARGET_POINTER_WIDTH", 2),
    ("CARGO_CFG_TARGET_VENDOR", 7),
    ("CARGO_CFG_UNIX", 0),
    ("CARGO_ENCODED_RUSTFLAGS", 98),
    ("CARGO_MANIFEST_DIR", 105),
    ("CARGO_MANIFEST_PATH", 116),
    ("CARGO_PKG_AUTHORS", 34),
    ("CARGO_PKG_DESCRIPTION", 202),
    ("CARGO_PKG_HOMEPAGE", 37),
    ("CARGO_PKG_LICENSE", 16),
    ("CARGO_PKG_LICENSE_FILE", 0),
    ("CARGO_PKG_NAME", 7),
    ("CARGO_PKG_README", 9),
    ("CARGO_PKG_REPOSITORY", 37),
    ("CARGO_PKG_RUST_VERSION", 4),
    ("CARGO_PKG_VERSION", 6),
    ("CARGO_PKG_VERSION_MAJOR", 2),
    ("CARGO_PKG_VERSION_MINOR", 1),
    ("CARGO_PKG_VERSION_PATCH", 1),
    ("CARGO_PKG_VERSION_PRE", 0),
    ("CARGO_TRIM_PATHS_REMAP", 0),
    ("CARGO_TRIM_PATHS_SCOPE", 4),
    ("DEBUG", 4),
    ("HOME", 5),
    ("HOST", 24),
    ("NONOS_FILE_ROOT", 101),
    ("NUM_JOBS", 1),
    ("OPT_LEVEL", 1),
    ("OUT_DIR", 105),
    ("PROFILE", 7),
    ("RUSTC", 20),
    ("RUSTDOC", 7),
    ("TARGET", 17),
];

fn blob(words: &[String]) -> Vec<u8> {
    words.iter().flat_map(|w| w.bytes().chain([0])).collect()
}

fn measured() -> Vec<String> {
    MEASURED.iter().map(|(n, l)| format!("{n}={}", "v".repeat(*l))).collect()
}

#[test]
fn the_measured_build_script_fits() {
    let env = measured();
    assert_eq!((env.len(), blob(&env).len()), (45, 1941), "the measurement");
    assert!(StartEnv::parse(&blob(&env)).is_ok());
}

/// The measured script, plus 24 features and two `links` dependencies
/// with three keys each naming a path below its unit: 75 variables and
/// about 3 KiB, past the 64 and 2048 of before.
#[test]
fn a_crate_with_features_and_links_fits() {
    let mut env = measured();
    env.extend((0..24).map(|i| format!("CARGO_FEATURE_FEATURE_{i:02}=1")));
    for dep in ["OPENSSL", "Z"] {
        for key in ["ROOT", "INCLUDE", "LIB"] {
            env.push(format!("DEP_{dep}_{key}={}", "p".repeat(110)));
        }
    }
    let bytes = blob(&env).len();
    assert!(env.len() > 64 && bytes > 2048, "{} variables, {bytes} bytes", env.len());
    assert!(env.len() <= ENV_VARS_MAX && bytes <= ENV_BYTES_MAX);
    assert!(StartEnv::parse(&blob(&env)).is_ok(), "{} variables, {bytes} bytes", env.len());
    let parsed = StartEnv::parse(&blob(&env)).ok();
    let script = String::from("/tmp/rustc/r.0/child/cargo/rg/release/build/x/build-script-build");
    assert!(
        parsed.is_some_and(|e| e.fits_beside(script.len())),
        "the header fits beside the script"
    );
}
