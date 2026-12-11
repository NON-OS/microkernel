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
//! engine.tide reaches its first model load: every call on its path from
//! `_start` to the first read of a model is inside the token the kernel installs
//! for it, by the capability tables of the kernel, so no start-time call
//! ends it. The path: the aarch64 hwcap words (MkArgs), the heap sizing
//! (MkProcStat, MkGetPid), the request loop (MkIpcRecvFrom, MkIpcReply),
//! the data of a model reads (MkDataImport, MkDataImportRead, MkDataRead,
//! MkDataStat), the clock (MkTimeMonotonic) and its exit (MkExit); in a
//! development build, the models drive too (MkDriveRead). The token is
//! the spawn gate `install_caps` over the sealed manifest and the spawn
//! grant, both read from their sources. Run with and without
//! `nonos-dev-attest` to cover both builds.

use super::cap_table::is_allowed;
use super::tide_grant::dev_drive_models;
use crate::capabilities::{bits_to_caps, Capability, CapabilityToken};
use crate::proofs::proofs_9::formal_model::caps_bits::install_caps;
use crate::syscall::numbers::SyscallNumber;

const MANIFEST: &str = include_str!("../../../../capsule_tide/Capsule.mk");

const START: [SyscallNumber; 11] = [
    SyscallNumber::MkArgs,
    SyscallNumber::MkProcStat,
    SyscallNumber::MkGetPid,
    SyscallNumber::MkIpcRecvFrom,
    SyscallNumber::MkIpcReply,
    SyscallNumber::MkDataImport,
    SyscallNumber::MkDataImportRead,
    SyscallNumber::MkDataRead,
    SyscallNumber::MkDataStat,
    SyscallNumber::MkTimeMonotonic,
    SyscallNumber::MkExit,
];

/// The capability word of a manifest field.
fn caps(key: &str) -> u64 {
    let line = MANIFEST.lines().find(|l| l.starts_with(key)).unwrap_or_else(|| panic!("{key}"));
    let hex = line.split(":=").nth(1).unwrap().trim().trim_start_matches("0x");
    u64::from_str_radix(hex, 16).unwrap()
}

/// The word Tide installs with: required, and of the optional set (the
/// development seal added to it in a development build) what the spawn
/// grants beyond the required set.
fn installed() -> u64 {
    let dev =
        if cfg!(feature = "nonos-dev-attest") { caps("CAPSULE_DEV_OPTIONAL_CAPS") } else { 0 };
    install_caps(
        caps("CAPSULE_REQUIRED_CAPS"),
        caps("CAPSULE_OPTIONAL_CAPS") | dev,
        dev_drive_models(),
    )
}

fn allowed(n: SyscallNumber) -> bool {
    is_allowed(&CapabilityToken::with_caps(&bits_to_caps(installed())), n, false)
}

#[test]
fn every_call_to_the_first_model_load_is_installed() {
    let refused: Vec<_> = START.iter().filter(|n| !allowed(**n)).collect();
    assert!(refused.is_empty(), "engine.tide's token {:#x} refuses {refused:?}", installed());
}

/// The drive read is a development build alone: its seal and its spawn
/// both carry DriveModels, and a release build neither, so a release
/// reseal that adds it changes this test with it.
#[test]
fn the_models_drive_is_read_in_a_development_build_alone() {
    let dev = cfg!(feature = "nonos-dev-attest");
    assert_eq!(dev_drive_models() == Capability::DriveModels.bit(), dev);
    assert_eq!(allowed(SyscallNumber::MkDriveRead), dev);
}
