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

//! Plain words for each refusal an object call answers (object_new, the
//! endpoint and notification calls, and the cap_ calls), so a program can
//! tell a person what went wrong: each errno as the kernel means it for
//! these calls (src/syscall/microkernel/capability/errno_of.rs, refusal.rs).

/// What the refusal `errno` (negative, as the calls return it) means.
pub fn refusal_words(errno: i64) -> &'static str {
    match errno {
        -1 => "the capability does not carry the right this needs",
        -2 => "nothing is held at that handle",
        -3 => "this program has no capability table, or the other side has ended",
        -5 => "the kernel found its capability records inconsistent and refused",
        -9 => "that handle is not valid",
        -11 => "not now: nothing was waiting, or this program holds as many objects as it may",
        -12 => "the kernel has no memory for it",
        -14 => "a buffer given to the call could not be read or written",
        -16 => "that slot is already taken, or this thread is inside another call",
        -22 => "that kind, length or value does not fit",
        -28 => "every object the kernel can hold is in use",
        -32 => "the call was cancelled: its capability was taken back, or the other side ended",
        -110 => "the wait ran out",
        -114 => "this thread still owes a reply",
        _ => "the call was refused",
    }
}
