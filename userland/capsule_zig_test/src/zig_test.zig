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

//! zig-test: Zig std on NONOS through the NONOS C library, run as a
//! development tool capsule (userland/capsule_zig_test). One line per check,
//! `PASS NAME` or `FAIL NAME`, then `zig-test: N/7`; the exit status is 0
//! only when every check passes (zig_test.expected).

const std = @import("std");
const cases = @import("cases.zig");

pub fn main(init: std.process.Init) u8 {
    var buf: [256]u8 = undefined;
    var w = std.Io.File.stdout().writerStreaming(init.io, &buf);
    const results = [_]struct { []const u8, bool }{
        .{ "alloc", cases.alloc(init.gpa) },
        .{ "file", cases.file(init.io, init.gpa) },
        .{ "length", cases.length(init.io) },
        .{ "thread", cases.thread() },
        .{ "clock", cases.clock(init.io) },
        .{ "args", cases.args(init.minimal.args) },
        .{ "environ", cases.environ(init.environ_map) },
    };
    var passed: usize = 0;
    for (results) |r| {
        if (r[1]) passed += 1;
        w.interface.print("{s} {s}\n", .{ if (r[1]) "PASS" else "FAIL", r[0] }) catch return 2;
    }
    w.interface.print("zig-test: {d}/{d}\n", .{ passed, results.len }) catch return 2;
    w.interface.flush() catch return 2;
    return if (passed == results.len) 0 else 1;
}
