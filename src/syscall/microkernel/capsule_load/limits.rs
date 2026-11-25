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

//! The most bytes each capsule artifact may be, held before anything is
//! copied in. MkCapsuleLoad needs only the CoreExec, IPC and Memory every
//! process has, and every installed capsule's signed manifest is public, so
//! whatever the kernel does with these bytes before the signature check is
//! done for anyone. Each blob took up to 16 MiB, and the arguments were split
//! into one heap string per word before the signature was looked at: 16 MiB
//! of "a\0" is eight million allocations, which exhausts the kernel heap,
//! and the allocator's failure path powers the machine off.
//!
//! Every bound is above any real artifact (the largest in nonos-data/trust
//! are a 5.5 KiB certificate, a 4 KiB manifest and a 114 KiB trailer) and far
//! below what a heap can lose. The arguments are held to what a process may
//! ever be given (ARGV_BYTES_MAX, which handle.rs pins this to), plus the
//! one NUL a writer may end with. Pure, so the host proofs hold it.

/// A capsule's ELF: the one large artifact.
pub(crate) const MAX_ELF: usize = 16 * 1024 * 1024;
/// A NONOS-ID certificate: at most four publisher keys, two algorithms each.
pub(crate) const MAX_CERT: usize = 64 * 1024;
/// A signed manifest: at most four publisher signatures.
pub(crate) const MAX_MANIFEST: usize = 64 * 1024;
/// A STARK attestation trailer, as local_verify.rs bounds it.
pub(crate) const MAX_TRAILER: usize = 1024 * 1024;
/// The arguments, NUL-separated: what MkArgs can ever hand back, and a
/// trailing NUL.
pub(crate) const MAX_ARGS: usize = 4096 + 1;

/// Whether a blob of `len` bytes may be copied in at all: never empty, never
/// past its bound.
pub(crate) const fn fits(len: u32, max: usize) -> bool {
    let n = len as usize;
    n != 0 && n <= max
}
