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

//! The release keys the installer checks the first stage against, written by
//! the code of the UEFI loader (nonos-bootloader/build_trust.rs), as the stage
//! itself is built: the Ed25519 key (NONOS_TRUST_ANCHOR_PUBKEY, or the seed at
//! NONOS_SIGNING_KEY) and the ML-DSA-65 key (NONOS_MLDSA65_PUBKEY). A build
//! without either stops; the attestation root is that of the stage, not needed here.

#![allow(dead_code)]

use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../nonos-bootloader/build_trust.rs");
    println!("cargo:rerun-if-changed=../../nonos-bootloader/build_trust");
    for var in [
        "NONOS_SIGNING_KEY",
        "NONOS_TRUST_ANCHOR_PUBKEY",
        "NONOS_MLDSA65_PUBKEY",
        "SOURCE_DATE_EPOCH",
    ] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    generate_keys();
}

include!("../../nonos-bootloader/build_trust.rs");

fn production_mode() -> bool {
    true
}

fn dev_mode() -> bool {
    false
}

fn build_timestamp_secs() -> u64 {
    env::var("SOURCE_DATE_EPOCH").ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}
