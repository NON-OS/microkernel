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

//! The capability names of the kernel, each at the index of its bit in a
//! `caps_bits` mask (`src/capabilities/types/defs.rs`), and the twenty-one that no
//! role may ever hold. Names, not bits, cross the wire, so this list is how
//! a host knows a name: a name not on it is unknown.

/// Every kernel capability, at the index of its bit.
#[rustfmt::skip]
pub const KERNEL_CAPS: [&str; 52] = [
    "CoreExec", "IO", "Network", "IPC", "Memory", "Crypto", "FileSystem", "Hardware",
    "Debug", "Admin", "RegisterService", "GraphicsDisplayQuery", "GraphicsSurfaceCreate",
    "GraphicsSurfaceMap", "GraphicsPresent", "DeviceEnum", "Driver", "Mmio", "Irq", "Dma",
    "Pio", "InputSource", "TimeSet", "SpawnBroker", "SpawnWindow", "ProcessControl",
    "StoreWrite", "EnrolDevRoot", "Keyring", "Entropy", "AppInstall", "AttestRead",
    "ForeignExec", "LocalSign", "StreamImport", "DeviceSecret", "InputConsumer",
    "CameraCapture", "MicrophoneCapture", "ScreenCapture", "UserFiles", "AcpiOwner",
    "PolicyPush", "PowerControl", "ProcessSpawn", "Workbench", "RawNetInject", "RawNetCapture",
    "DrivePackages", "DriveModels", "ThreadRedirect", "Enrol",
];

/// Never in any ceiling: a login must never be able to mint authority,
/// reach the secrets of the machine, or see or hear what is in front of the
/// machine: its camera, microphone or screen (nsh-v1-refusals.md), reach
/// the person files on the volume past the broker, or hold one of Admin
/// three slices: run the AML of the firmware, push policy, or power the machine off,
/// or seal what a developer workbench built; nor put hand-built packets on the
/// wire or read other hosts' frames, which the net.raw of only a lab build does.
/// Nor `SpawnWindow`: the kernel bounds a loaded capsule by its parent
/// capabilities unless the parent is a launcher, one holding `SpawnWindow`
/// (`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs`), so
/// a session holding it could load past its own ceiling. Nor the drive
/// rights, `DrivePackages` and `DriveModels`: a whole data drive is read by
/// the vfs and engine.tide alone.
#[rustfmt::skip]
pub const FORBIDDEN: [&str; 21] = [
    "AcpiOwner", "Admin", "CameraCapture", "Debug", "DeviceSecret", "DriveModels",
    "DrivePackages", "Enrol", "EnrolDevRoot", "Keyring", "LocalSign", "MicrophoneCapture", "PolicyPush",
    "PowerControl", "RawNetCapture", "RawNetInject", "ScreenCapture", "SpawnWindow",
    "ThreadRedirect", "UserFiles", "Workbench",
];

/// The bit a capability name stands for, or `None` for a name the kernel
/// does not have.
pub fn bit(name: &[u8]) -> Option<u32> {
    let at = KERNEL_CAPS.iter().position(|n| n.as_bytes() == name)?;
    u32::try_from(at).ok()
}

/// The mask of the forbidden capabilities.
pub fn forbidden_mask() -> u64 {
    FORBIDDEN.iter().filter_map(|n| bit(n.as_bytes())).fold(0, |m, b| m | 1 << b)
}
