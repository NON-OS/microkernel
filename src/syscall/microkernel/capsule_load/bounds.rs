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

//! How large each artifact of MkCapsuleLoad, MkProcSpawn and MkCapsuleVerify
//! may be, and the pieces it is copied in. No kernel types: kernel_proofs
//! mounts this file.
//!
//! Every artifact used to take up to 16 MiB, so one call could have the
//! kernel zero and copy 80 MiB before it read a byte of any of them. Only
//! the image needs that much. copy.rs holds the other bounds, at compile
//! time, to the largest encoding each decoder accepts.

/// The image: as large as the installer reads from the store.
pub(crate) const ELF_MAX: usize = 16 * 1024 * 1024;
/// A nonos-id certificate or a capsule manifest. Both decoders refuse
/// trailing bytes and bound every count and length; the largest either
/// accepts is under 40 KiB.
pub(crate) const RECORD_MAX: usize = 64 * 1024;
/// A v4 attestation trailer: a proof of at most 256 KiB and, before it, a
/// header and a path of at most 1054 bytes.
pub(crate) const TRAILER_MAX: usize = 260 * 1024;
/// The argument blob: the bound of argv, ARGV_BYTES_MAX.
pub(crate) const ARGS_MAX: usize = 32768;
/// How much is copied between two yields of the CPU.
pub(crate) const PIECE: usize = 256 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Artifact {
    Elf,
    Cert,
    Manifest,
    Trailer,
    Args,
}

impl Artifact {
    pub(crate) const fn max(self) -> usize {
        match self {
            Artifact::Elf => ELF_MAX,
            Artifact::Cert | Artifact::Manifest => RECORD_MAX,
            Artifact::Trailer => TRAILER_MAX,
            Artifact::Args => ARGS_MAX,
        }
    }
}

/// Whether a blob of `len` bytes may be copied as `kind`: never empty, never
/// past its bound.
pub(crate) fn admitted(kind: Artifact, len: u32) -> bool {
    let n = len as usize;
    n != 0 && n <= kind.max()
}

/// The (offset, length) pieces a blob of `len` bytes is copied in, in order,
/// none longer than PIECE.
pub(crate) fn pieces(len: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..len).step_by(PIECE).map(move |at| (at, (len - at).min(PIECE)))
}

/// Every artifact of one call at its bound.
pub(crate) const CALL_MAX: usize = ELF_MAX + 2 * RECORD_MAX + TRAILER_MAX + ARGS_MAX;
/// What all calls in flight may hold at once: two calls at their bound.
/// Each call bound alone left no limit on calls side by side, and five
/// threads of one capsule took the heap to its floor (NKA-2026-001).
pub(crate) const IN_FLIGHT_MAX: usize = 2 * CALL_MAX;

/// What the calls of one process may hold at once: one call at its bound,
/// half of IN_FLIGHT_MAX, so another process always has a call's room.
pub(crate) const OWN_MAX: usize = CALL_MAX;

/// Whether a call of `total` bytes may start while its own process holds
/// `own`: the two stay within OWN_MAX.
pub(crate) fn own_admitted(own: usize, total: usize) -> bool {
    own.checked_add(total).is_some_and(|sum| sum <= OWN_MAX)
}

/// The bytes a call holds for `blobs`, each counted at most to its bound:
/// a length past it is refused by the copy, with EINVAL, not here.
pub(crate) fn call_bytes(blobs: &[(Artifact, u32)]) -> usize {
    blobs.iter().map(|&(kind, len)| (len as usize).min(kind.max())).sum()
}

/// Whether a call holding `total` bytes may start while `in_flight` bytes
/// are held by others: the sum stays within IN_FLIGHT_MAX, and the heap
/// `free` bytes less `total` stay at or above `floor`.
pub(crate) fn hold_admitted(in_flight: usize, total: usize, free: usize, floor: usize) -> bool {
    let within = in_flight.checked_add(total).is_some_and(|sum| sum <= IN_FLIGHT_MAX);
    let left = free.checked_sub(total).is_some_and(|left| left >= floor);
    within && left
}
