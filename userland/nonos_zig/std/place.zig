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

//! Where the std runner stands, kept in /tmp so a run that ended the
//! process, or was stopped, resumes after the test that was running: the
//! index, the state (r running, n next, d done) and the counts so far.

const std = @import("std");
const c = std.c;
const out = @import("out.zig");

pub const at_file = "/tmp/zig-std.at";
pub const done_file = "/tmp/zig-std.done";
/// Where the tests run: testing.tmpDir makes its trees under .zig-cache in
/// the working directory, and only below /tmp may the store keep a link.
pub const home = "/tmp/zig-std";

pub const Counts = struct { pass: u32 = 0, fail: u32 = 0, crash: u32 = 0, skip: u32 = 0 };

pub const Place = struct { at: u32 = 0, state: u8 = 'n', counts: Counts = .{} };

/// Write the place, replacing the file whole.
pub fn mark(p: Place) void {
    var buf: [96]u8 = undefined;
    const k = p.counts;
    const line = std.fmt.bufPrint(&buf, "{d} {c} {d} {d} {d} {d}\n", .{
        p.at, p.state, k.pass, k.fail, k.crash, k.skip,
    }) catch return;
    const fd = c.open(at_file, .{ .ACCMODE = .WRONLY, .CREAT = true, .TRUNC = true }, @as(c_uint, 0o644));
    if (fd < 0) return;
    defer _ = c.close(fd);
    _ = c.write(fd, line.ptr, line.len);
}

/// The place the file holds, or none.
pub fn read() ?Place {
    const fd = c.open(at_file, .{ .ACCMODE = .RDONLY }, @as(c_uint, 0));
    if (fd < 0) return null;
    defer _ = c.close(fd);
    var buf: [96]u8 = undefined;
    const n = c.read(fd, &buf, buf.len);
    if (n <= 0) return null;
    return parse(buf[0..@intCast(n)]);
}

/// "AT STATE PASS FAIL CRASH SKIP", or none when it is not that.
pub fn parse(text: []const u8) ?Place {
    var it = std.mem.tokenizeAny(u8, text, " \n");
    const at = std.fmt.parseUnsigned(u32, it.next() orelse return null, 10) catch return null;
    const state = it.next() orelse return null;
    if (state.len != 1 or std.mem.indexOfScalar(u8, "rnd", state[0]) == null) return null;
    var k: [4]u32 = undefined;
    for (&k) |*v| v.* = std.fmt.parseUnsigned(u32, it.next() orelse return null, 10) catch return null;
    return .{ .at = at, .state = state[0], .counts = .{ .pass = k[0], .fail = k[1], .crash = k[2], .skip = k[3] } };
}

/// True when this boot already finished the run.
pub fn done() bool {
    const fd = c.open(done_file, .{ .ACCMODE = .RDONLY }, @as(c_uint, 0));
    if (fd < 0) return false;
    _ = c.close(fd);
    return true;
}

/// Make `home` and work in it; a test that cannot finds its tree where it was.
pub fn enter() void {
    _ = c.mkdir(home, 0o755);
    _ = c.chdir(home);
}

/// Record that the run is complete in this boot, keeping its SUMMARY line
/// for a resume after it to say again.
pub fn finish(summary: []const u8) void {
    const fd = c.open(done_file, .{ .ACCMODE = .WRONLY, .CREAT = true, .TRUNC = true }, @as(c_uint, 0o644));
    if (fd < 0) return;
    defer _ = c.close(fd);
    _ = c.write(fd, summary.ptr, summary.len);
}

/// The SUMMARY line the done mark keeps, or, for a mark that keeps none,
/// that the run is complete.
pub fn keptSummary(buf: []u8) []const u8 {
    const none = "SUMMARY already complete in this boot";
    const fd = c.open(done_file, .{ .ACCMODE = .RDONLY }, @as(c_uint, 0));
    if (fd < 0) return none;
    defer _ = c.close(fd);
    const n = c.read(fd, buf.ptr, buf.len);
    if (n <= 0) return none;
    const text = buf[0..@intCast(n)];
    const line = text[0 .. std.mem.indexOfScalar(u8, text, '\n') orelse text.len];
    return if (std.mem.startsWith(u8, line, "SUMMARY total ")) line else none;
}

/// Where this run starts, from its argument and the file.
pub fn begin(arg: ?[]const u8, names: anytype) Place {
    const a = arg orelse return .{};
    if (!std.mem.eql(u8, a, "resume")) return .{ .at = std.fmt.parseUnsigned(u32, a, 10) catch 0 };
    var p = read() orelse return .{};
    if (p.state == 'r' and p.at < names.len) {
        var buf: [256]u8 = undefined;
        out.record("CRASH {s} (it ended the process or was stopped)", .{out.name(names[p.at].name, &buf)});
        p.counts.crash += 1;
        p.at += 1;
    }
    return p;
}
