// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The trust anchors the stage checks the kernel against, written by the
//! UEFI loader code (nonos-bootloader/build_trust.rs), so the two
//! cannot disagree about which kernel they admit.
//!
//! The stage has no development mode. It always needs the Ed25519 key
//! (NONOS_TRUST_ANCHOR_PUBKEY, or the seed at NONOS_SIGNING_KEY), the
//! ML-DSA-65 key (NONOS_MLDSA65_PUBKEY) and the kernel enrolled
//! attestation root (NONOS_KERNEL_ATTEST_ROOT, never zero), and a build
//! without one stops.

use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../nonos-bootloader/build_trust.rs");
    println!("cargo:rerun-if-changed=../nonos-bootloader/build_trust");
    for var in [
        "NONOS_SIGNING_KEY",
        "NONOS_TRUST_ANCHOR_PUBKEY",
        "NONOS_MLDSA65_PUBKEY",
        "NONOS_KERNEL_ATTEST_ROOT",
        "NONOS_APPLE_ROLLBACK_FLOOR",
        "SOURCE_DATE_EPOCH",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    // The floor first: a stage built without one stops before anything else.
    generate_floor();
    generate_keys();
    generate_kernel_attest_root();
}

/// The rollback floor (docs/apple/rollback.md, option 1): the lowest signed
/// rollback index the stage admits, from NONOS_APPLE_ROLLBACK_FLOOR, which
/// every build must name; 0 is named, never assumed. A stage built with a
/// forgotten floor would admit every signed kernel, so an unset or empty
/// floor stops the build. Raising it is building and installing a new
/// stage, which takes the owner in recoveryOS.
fn generate_floor() {
    let named = env::var("NONOS_APPLE_ROLLBACK_FLOOR").unwrap_or_default();
    if named.trim().is_empty() {
        panic!(
            "NONOS_APPLE_ROLLBACK_FLOOR is unset: name the stage's rollback floor \
             (make APPLE_ROLLBACK_FLOOR=<n>; 0 only for a lab stage)"
        );
    }
    let floor: u32 = named.trim().parse().expect("NONOS_APPLE_ROLLBACK_FLOOR is not a u32");
    let out_dir = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out_dir).join("floor.rs");
    fs::write(out, format!("pub const ROLLBACK_FLOOR: u32 = {floor};\n")).unwrap();
}

include!("../nonos-bootloader/build_trust.rs");

/// As a production loader: every anchor named, none made up.
fn production_mode() -> bool {
    true
}

fn dev_mode() -> bool {
    false
}

/// The keys file records when it was built; SOURCE_DATE_EPOCH keeps that
/// reproducible, and without it the stage records 0 rather than the clock.
fn build_timestamp_secs() -> u64 {
    env::var("SOURCE_DATE_EPOCH").ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}
