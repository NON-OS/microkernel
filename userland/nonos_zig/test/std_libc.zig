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

//! Zig std over the NONOS C library: the allocator, a file written and read
//! back under /tmp, a thread joined, and two clock readings. Each check
//! prints one line, `ok NAME` or `FAIL NAME`; the last line is `zig-std: N/4`
//! and the exit status is 0 only when all four pass (std_libc.expected).

const std = @import("std");

const path = "/tmp/nonos-zig-std.txt";
const text = "NONOS zig std over nonos_musl\n";

fn alloc(gpa: std.mem.Allocator) bool {
    const buf = gpa.alloc(u64, 4096) catch return false;
    defer gpa.free(buf);
    for (buf, 0..) |*slot, i| slot.* = i * 3;
    var sum: u64 = 0;
    for (buf) |v| sum += v;
    return sum == 3 * 4095 * 4096 / 2;
}

fn file(io: std.Io, gpa: std.mem.Allocator) bool {
    const dir = std.Io.Dir.cwd();
    dir.writeFile(io, .{ .sub_path = path, .data = text }) catch return false;
    defer dir.deleteFile(io, path) catch {};
    const back = dir.readFileAlloc(io, path, gpa, .limited(4096)) catch return false;
    defer gpa.free(back);
    return std.mem.eql(u8, back, text);
}

fn work(out: *u64) void {
    var acc: u64 = 0;
    var i: u64 = 1;
    while (i <= 1000) : (i += 1) acc += i;
    out.* = acc;
}

fn thread() bool {
    var got: u64 = 0;
    const t = std.Thread.spawn(.{}, work, .{&got}) catch return false;
    t.join();
    return got == 500500;
}

fn clock(io: std.Io) bool {
    const a = std.Io.Clock.awake.now(io).toNanoseconds();
    const b = std.Io.Clock.awake.now(io).toNanoseconds();
    const wall = std.Io.Clock.real.now(io).toMilliseconds();
    return b >= a and wall > 0;
}

pub fn main(init: std.process.Init) u8 {
    var buf: [256]u8 = undefined;
    var w = std.Io.File.stdout().writerStreaming(init.io, &buf);
    const results = [_]struct { []const u8, bool }{
        .{ "alloc", alloc(init.gpa) },
        .{ "file", file(init.io, init.gpa) },
        .{ "thread", thread() },
        .{ "clock", clock(init.io) },
    };
    var passed: usize = 0;
    for (results) |r| {
        if (r[1]) passed += 1;
        w.interface.print("{s} {s}\n", .{ if (r[1]) "ok" else "FAIL", r[0] }) catch return 2;
    }
    w.interface.print("zig-std: {d}/{d}\n", .{ passed, results.len }) catch return 2;
    w.interface.flush() catch return 2;
    return if (passed == results.len) 0 else 1;
}
