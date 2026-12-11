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

//! A program that traps into the kernel itself, past the C library (getpid,
//! by the trap of the machine it is built for): nonos-zig must refuse to
//! link it (run.sh).

const builtin = @import("builtin");

pub fn main() u8 {
    const pid = switch (builtin.cpu.arch) {
        .x86_64 => asm volatile ("syscall"
            : [ret] "={rax}" (-> u64),
            : [number] "{rax}" (@as(u64, 39)),
            : .{ .rcx = true, .r11 = true, .memory = true }),
        .aarch64 => asm volatile ("svc #0"
            : [ret] "={x0}" (-> u64),
            : [number] "{x8}" (@as(u64, 172)),
            : .{ .memory = true }),
        else => @compileError("nonos-zig builds for x86_64 and aarch64"),
    };
    return @truncate(pid);
}
