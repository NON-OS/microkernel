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

//! A program that traps into the kernel itself, past the C library: nonos-zig
//! must refuse to link it (run.sh).

pub fn main() u8 {
    const pid = asm volatile ("syscall"
        : [ret] "={rax}" (-> u64),
        : [number] "{rax}" (@as(u64, 39)),
        : .{ .rcx = true, .r11 = true, .memory = true });
    return @truncate(pid);
}
