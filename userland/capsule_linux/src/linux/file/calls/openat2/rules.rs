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

//! open_how 24-byte size, the RESOLVE_ bits 0x01 to 0x20, __O_TMPFILE, and
//! VALID_OPEN_FLAGS, as Linux defines them.

/*
 * struct open_how size and RESOLVE_ flags, and the open flags it may
 * carry, as Linux defines them. A file of their own, apart from the entry
 * and the guest, so the host proofs mount the checks that read them.
 */

pub(super) const OPEN_HOW: usize = 24;

pub(super) const NO_XDEV: u64 = 0x01;

pub(super) const NO_MAGICLINKS: u64 = 0x02;

pub(super) const NO_SYMLINKS: u64 = 0x04;

pub(super) const BENEATH: u64 = 0x08;

pub(super) const IN_ROOT: u64 = 0x10;

pub(super) const CACHED: u64 = 0x20;

/*
 * __O_TMPFILE: the bit that makes O_TMPFILE make a file. O_TMPFILE itself
 * carries O_DIRECTORY too, which makes nothing, so a mode beside
 * O_DIRECTORY alone is refused as Linux refuses it.
 */
pub(super) const TMPFILE: u64 = 0o20000000;

/* Every open flag Linux knows (VALID_OPEN_FLAGS). */
pub(super) const VALID: u64 = 0o37777703;
