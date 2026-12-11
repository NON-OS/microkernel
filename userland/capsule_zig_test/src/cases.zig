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

//! The checks zig-test runs, each true when Zig std did what it should
//! over the NONOS C library: memory, a file and its length as statx reports
//! it, a thread, the clocks, the arguments and the environment.

const std = @import("std");

const path = "/tmp/nonos-zig-test.txt";
const text = "NONOS zig-test, std over the NONOS C library\n";

pub fn alloc(gpa: std.mem.Allocator) bool {
    const buf = gpa.alloc(u64, 1 << 16) catch return false;
    defer gpa.free(buf);
    for (buf, 0..) |*slot, i| slot.* = i;
    var sum: u64 = 0;
    for (buf) |v| sum += v;
    return sum == (1 << 16) * ((1 << 16) - 1) / 2;
}

pub fn file(io: std.Io, gpa: std.mem.Allocator) bool {
    const dir = std.Io.Dir.cwd();
    dir.writeFile(io, .{ .sub_path = path, .data = text }) catch return false;
    defer dir.deleteFile(io, path) catch {};
    const back = dir.readFileAlloc(io, path, gpa, .limited(4096)) catch return false;
    defer gpa.free(back);
    return std.mem.eql(u8, back, text);
}

/// The length and kind of a file, as statx gives them to Zig std.
pub fn length(io: std.Io) bool {
    const dir = std.Io.Dir.cwd();
    dir.writeFile(io, .{ .sub_path = path, .data = text }) catch return false;
    defer dir.deleteFile(io, path) catch {};
    const st = dir.statFile(io, path, .{}) catch return false;
    return st.size == text.len and st.kind == .file;
}

fn work(out: *u64) void {
    var acc: u64 = 0;
    var i: u64 = 1;
    while (i <= 1000) : (i += 1) acc += i;
    out.* = acc;
}

pub fn thread() bool {
    var got: u64 = 0;
    const t = std.Thread.spawn(.{}, work, .{&got}) catch return false;
    t.join();
    return got == 500500;
}

pub fn clock(io: std.Io) bool {
    const a = std.Io.Clock.awake.now(io).toNanoseconds();
    const b = std.Io.Clock.awake.now(io).toNanoseconds();
    const wall = std.Io.Clock.real.now(io).toMilliseconds();
    return b >= a and wall > 0;
}

/// The program name comes first among the arguments, and is not empty.
pub fn args(a: std.process.Args) bool {
    var it = a.iterate();
    const first = it.next() orelse return false;
    return first.len > 0;
}

/// The environment map std builds at start takes a name and gives it back.
pub fn environ(map: *std.process.Environ.Map) bool {
    map.put("NONOS_ZIG_TEST", "1") catch return false;
    const got = map.get("NONOS_ZIG_TEST") orelse return false;
    return std.mem.eql(u8, got, "1");
}
