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

//! Output, the package store, the data volume, attestation, the log and enrolment.

use crate::syscall::abi::tag4;

/// Program stdout: the `proc.<pid>` inbox of the caller, never serial; needs only IPC.
pub const SYS_STDOUT_WRITE: u64 = tag4(b"MSOW");
/// Program stderr: by the stderr route of the process, which by default is its
/// stdout; needs only IPC.
pub const SYS_STDERR_WRITE: u64 = tag4(b"MSEW");
/// Output the launcher of only the caller reads: never serial, whatever the caps.
pub const SYS_PRIVATE_WRITE: u64 = tag4(b"MPVW");
/// The sectors of the package store, written and read on the disk the block layer chose.
pub const SYS_STORE_WRITE: u64 = tag4(b"MSWR");
pub const SYS_STORE_READ: u64 = tag4(b"MSRR");
/// Whether this boot keeps anything: 1 once the person chose it, else 0.
pub const SYS_KEEPING: u64 = tag4(b"MKEP");
/// The data volume: a verified import, the size of a file, a range of it, a passphrase.
pub const SYS_DATA_IMPORT: u64 = tag4(b"MDIM");
pub const SYS_DATA_STAT: u64 = tag4(b"MDST");
pub const SYS_DATA_READ: u64 = tag4(b"MDRD");
/// A range of a plan import, written by the drive into a lent surface (Tide direct reads).
pub const SYS_DATA_IMPORT_READ: u64 = tag4(b"MDIR");
/// Sectors of a read-only data drive, by role (block_device/data_drive).
pub const SYS_DRIVE_READ: u64 = tag4(b"MDVR");
/// A file of the packages drive walked, every chunk checked, and proved to be the image of the caller.
pub const SYS_DRIVE_PROOF: u64 = tag4(b"MDVP");
/// A toolchain bundle of the tools partition, by index (fs/toolchains).
pub const SYS_TOOLCHAIN_LIST: u64 = tag4(b"MTCL");
/// Checked bytes of the body of a toolchain bundle (fs/toolchains).
pub const SYS_TOOLCHAIN_READ: u64 = tag4(b"MTCR");
pub const SYS_DATA_PASSPHRASE: u64 = tag4(b"MDPW");
/// The data volume key sealed once more for the first boot of the next release.
pub const SYS_DATA_HANDOVER: u64 = tag4(b"MDHO");
/// An import fed chunk by chunk, by a capsule holding StreamImport (model fetch, prove).
pub const SYS_DATA_FEED_BEGIN: u64 = tag4(b"MDFB");
pub const SYS_DATA_FEED: u64 = tag4(b"MDFD");
pub const SYS_DATA_REMOVE: u64 = tag4(b"MDRM");
/// The person files' objects, by number: those of the user-files broker, with UserFiles.
pub const SYS_USER_OBJ_PUT: u64 = tag4(b"MUOP");
pub const SYS_USER_OBJ_READ: u64 = tag4(b"MUOR");
pub const SYS_USER_OBJ_SIZE: u64 = tag4(b"MUOS");
pub const SYS_USER_OBJ_DROP: u64 = tag4(b"MUOD");
pub const SYS_ATTEST_STATUS: u64 = tag4(b"MAST");
/// The roots, depths and epochs the gates check against, as a versioned record.
pub const SYS_ATTEST_POLICY: u64 = tag4(b"MAPY");
/// The verdict of the kernel on the bootloader that started it, as a versioned record.
pub const SYS_BOOT_ATTEST: u64 = tag4(b"MBTA");
/// The verdict of the boot aggregate over the capsule manifests, as a versioned record.
pub const SYS_BOOT_AGGREGATE: u64 = tag4(b"MBAG");
/// How this boot was let in: rollback state, scheme, floor, key class, refusal.
pub const SYS_BOOT_FACTS: u64 = tag4(b"MBFC");
/// A signed attestation document; then the entries its registry root folds, to recompute it.
pub const SYS_ATTEST_DOC: u64 = tag4(b"MADC");
pub const SYS_ATTEST_ENTRIES: u64 = tag4(b"MAEN");
/// The last of what the kernel wrote to its serial console, kept in memory.
pub const SYS_LOG_TAIL: u64 = tag4(b"MLOG");
pub const SYS_BOOT_CENSUS: u64 = tag4(b"MCEN");
/// This machine TPM-derived device secret, to the one capsule holding DeviceSecret.
pub const SYS_DEVICE_SECRET: u64 = tag4(b"MDVS");
/// The bootloader and the kernel slot of the device proof, to the same capsule.
pub const SYS_BOOT_SLOTS: u64 = tag4(b"MBSL");
/// The TPM half of Enrollment: the EK, its certificate, the AK, activation, signing.
pub const SYS_ENROLL: u64 = tag4(b"MENR");
/// A chunk of the image this machine booted, for the installer to write.
pub const SYS_INSTALL_SOURCE: u64 = tag4(b"MISR");
/// The manufacturer of the TPM, vendor string and firmware version, read only.
pub const SYS_TPM_VENDOR: u64 = tag4(b"MTPV");
/// The person yes on the console before a receipt leaves: ask, then redeem.
pub const SYS_SEND_CONSENT_ASK: u64 = tag4(b"MSCA");
pub const SYS_SEND_CONSENT_REDEEM: u64 = tag4(b"MSCR");
/// The send path takes the approval, once, for the digest it is sending.
pub const SYS_SEND_CONSENT_TAKE: u64 = tag4(b"MSCT");
