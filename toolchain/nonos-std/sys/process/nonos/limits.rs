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

//! The stream routes a spawn names, and the sizes of the argument blob and of each pipe read and
//! write.

// The stdout route of the child, in the reserved word of MkProcSpawn
// (process::stdio_route in the kernel): a pipe this process reads, the
// stdout of this process, or nowhere.
pub(super) const ROUTE_PIPE: u32 = 1;

pub(super) const ROUTE_PARENT: u32 = 2;

pub(super) const ROUTE_NULL: u32 = 3;

// The stderr route of the child, in bits 2-3 of the same word: the same
// values but for 0, which sends stderr on along the stdout route.
pub(super) const STDERR_SHIFT: u32 = 2;

pub(super) const STDERR_AS_STDOUT: u32 = 0;

// The stdin route of the child, in bits 4-5 of the same word: the stdin of
// this process, inherited.
pub(super) const STDIN_PARENT: u32 = 1 << 4;

/// The bound the kernel sets on the argument blob (ARGV_BYTES_MAX).
pub(super) const ARGV_MAX: usize = 32768;

/// The bound on its words (ARGV_WORDS_MAX), less the two hwcap words the
/// kernel puts beside a header on aarch64 and counts on every arch.
pub(super) const ARGV_WORDS: usize = 1024 - 2;

/// One MkProcOutput read; the kernel hands back whole messages.
pub(super) const OUT_CHUNK: usize = 4096;

/// One MkProcInput write.
pub(super) const IN_CHUNK: usize = 4096;
