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

//! The frame of the timer trampoline: the 20 words it saves on the kernel stack,
//! UserContext fields before fs_base, in order.

use crate::process::userspace::types::UserContext;

/// The words the trampoline saves: UserContext fields before fs_base.
pub(super) const FRAME_WORDS: usize = 20;

// The words of the trampoline are the leading fields of UserContext, in order.
const _: () = assert!(core::mem::offset_of!(UserContext, fs_base) == FRAME_WORDS * 8);

/// The frame of the trampoline as a UserContext, with no thread pointer bases:
/// the trampoline does not save them.
pub(super) fn from_words(w: [u64; FRAME_WORDS]) -> UserContext {
    UserContext {
        r15: w[0],
        r14: w[1],
        r13: w[2],
        r12: w[3],
        r11: w[4],
        r10: w[5],
        r9: w[6],
        r8: w[7],
        rdi: w[8],
        rsi: w[9],
        rbp: w[10],
        rbx: w[11],
        rdx: w[12],
        rcx: w[13],
        rax: w[14],
        rip: w[15],
        cs: w[16],
        rflags: w[17],
        rsp: w[18],
        ss: w[19],
        fs_base: 0,
        gs_base: 0,
    }
}
