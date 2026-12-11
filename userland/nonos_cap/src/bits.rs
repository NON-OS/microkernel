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

pub const CAP_CORE_EXEC: u64 = 1;
pub const CAP_IO: u64 = 2;
pub const CAP_NETWORK: u64 = 4;
pub const CAP_IPC: u64 = 8;
pub const CAP_MEMORY: u64 = 16;
pub const CAP_CRYPTO: u64 = 32;
pub const CAP_FILESYSTEM: u64 = 64;
pub const CAP_HARDWARE: u64 = 128;
pub const CAP_DEBUG: u64 = 256;
pub const CAP_ADMIN: u64 = 512;
pub const CAP_REGISTER_SERVICE: u64 = 1024;
pub const CAP_GRAPHICS_DISPLAY_QUERY: u64 = 2048;
pub const CAP_GRAPHICS_SURFACE_CREATE: u64 = 4096;
pub const CAP_GRAPHICS_SURFACE_MAP: u64 = 8192;
pub const CAP_GRAPHICS_PRESENT: u64 = 16384;
pub const CAP_DEVICE_ENUM: u64 = 32768;
pub const CAP_DRIVER: u64 = 65536;
pub const CAP_MMIO: u64 = 131072;
pub const CAP_IRQ: u64 = 262144;
pub const CAP_DMA: u64 = 524288;
pub const CAP_PIO: u64 = 1048576;
pub const CAP_INPUT_SOURCE: u64 = 2097152;

// These six exist in the kernel and had no name here, so no capsule could
// declare them. The values are those of the kernel; see `Capability::bit` in
// `src/capabilities/types/bit.rs`, which is the only authority for what a bit
// means. Anything added there must be added here in the same commit.
pub const CAP_TIME_SET: u64 = 4194304;
pub const CAP_SPAWN_BROKER: u64 = 8388608;
pub const CAP_SPAWN_WINDOW: u64 = 16777216;
pub const CAP_PROCESS_CONTROL: u64 = 33554432;
pub const CAP_STORE_WRITE: u64 = 67108864;
/// Ask to enrol a signing root so software built on this machine runs on it.
/// Held by a build capsule and nothing else.
pub const CAP_ENROL_DEV_ROOT: u64 = 134217728;

/// Reach the keyring capsule, which stores and derives key material. Distinct
/// from `CAP_CRYPTO`, which is permission to operate on a key already held.
pub const CAP_KEYRING: u64 = 268435456;
/// Draw from the entropy capsule. Reseeding it needs `CAP_ADMIN` instead.
pub const CAP_ENTROPY: u64 = 536870912;
/// Reach the marketplace and install a capsule.
pub const CAP_APP_INSTALL: u64 = 1073741824;
/// Read the entries of the attestation registry.
pub const CAP_ATTEST_READ: u64 = 2147483648;
/// Host a foreign binary the kernel has not verified.
pub const CAP_FOREIGN_EXEC: u64 = 4294967296;
/// Mint a proof that this machine agreed to run bytes it installed itself.
pub const CAP_LOCAL_SIGN: u64 = 8589934592;
/// Stream a pinned file into the data volume. Held by the model fetcher alone.
pub const CAP_STREAM_IMPORT: u64 = 17179869184;
/// Receive this machine TPM-derived device secret. Held by nonos.prove alone.
pub const CAP_DEVICE_SECRET: u64 = 34359738368;
/// Drain and wait on the raw input ring. Held by input_router alone.
pub const CAP_INPUT_CONSUMER: u64 = 68719476736;
/// Take frames from a camera. Held by no capsule until a signed policy.
pub const CAP_CAMERA_CAPTURE: u64 = 137438953472;
/// Take samples from a microphone. Held by no capsule until a signed policy.
pub const CAP_MICROPHONE_CAPTURE: u64 = 274877906944;
/// Copy the whole screen. Held by no capsule until a signed policy.
pub const CAP_SCREEN_CAPTURE: u64 = 549755813888;
/// Keep the files of the person on the data volume. Held by the user-files broker alone.
pub const CAP_USER_FILES: u64 = 1099511627776;
/// Run the AML of the firmware and make the calls of the ACPI owner. Held by capsule_acpi alone.
pub const CAP_ACPI_OWNER: u64 = 2199023255552;
/// Push a policy decision to the kernel. Held by capsule_policy alone.
pub const CAP_POLICY_PUSH: u64 = 4398046511104;
/// Power the machine off or reset it. Held by capsule_power and capsule_acpi.
pub const CAP_POWER_CONTROL: u64 = 8796093022208;
/// Start a signed program from the store as the child of the caller, inside the caps of the caller.
pub const CAP_PROCESS_SPAWN: u64 = 17592186044416;
/// Seal and admit what a developer workbench built. Held by the workbench personality alone.
pub const CAP_WORKBENCH: u64 = 35184372088832;
/// Put a hand-built IP packet on the lab card. Held by net.raw, in a lab build alone.
pub const CAP_RAW_NET_INJECT: u64 = 70368744177664;
/// Read every frame the lab card hears. Held by net.raw, in a lab build alone.
pub const CAP_RAW_NET_CAPTURE: u64 = 140737488355328;
/// Read the packages data drive (toolchain trees). Held by the vfs alone.
pub const CAP_DRIVE_PACKAGES: u64 = 281474976710656;
/// Read the models data drive. Held by engine.tide alone.
pub const CAP_DRIVE_MODELS: u64 = 562949953421312;
/// Redirect a thread of its own process at its next return to user mode
/// (MkThreadRedirect, ADR 0002). Held by no capsule yet.
pub const CAP_THREAD_REDIRECT: u64 = 1125899906842624;
/// Read the TPM endorsement key, its certificate and the attestation key,
/// and activate a registrar credential (MkEnroll without AkSign). Held by
/// nsh.attest alone.
pub const CAP_ENROL: u64 = 2251799813685248;
