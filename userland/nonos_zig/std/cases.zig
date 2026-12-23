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

//! Tests the std runner is checked against (check.sh): a pass, a skip, a
//! failure, a leak, a logged error, a test that ends the process the first
//! time it runs, as a crash on NONOS would, the place the tests run in, and
//! which failures the runner takes for a missing Network permission.

const std = @import("std");

test "passes" {
    try std.testing.expect(1 + 1 == 2);
}
test "skips" {
    return error.SkipZigTest;
}
test "fails" {
    try std.testing.expect(false);
}
test "leaks" {
    _ = try std.testing.allocator.alloc(u8, 4);
}
test "logs: an error" {
    std.log.err("logged", .{});
}
test "ends the process" {
    std.c._exit(3);
}
test "after the end" {
    try std.testing.expect(true);
}
test "runs in /tmp/zig-std" {
    var buf: [64]u8 = undefined;
    const at = std.c.getcwd(&buf, buf.len) orelse return error.NoCwd;
    try std.testing.expectEqualStrings("/tmp/zig-std", std.mem.sliceTo(at, 0));
}
test "a missing network is a skip only for Io.net" {
    const denied = @import("root").denied;
    try std.testing.expect(denied.noNetwork("Io.net.test.test.UDP send and receive", error.NetworkDown));
    try std.testing.expect(denied.noNetwork("Io.net.test.test.resolve DNS", error.AccessDenied));
    try std.testing.expect(!denied.noNetwork("Io.net.test.test.listen on a unix socket", error.OperationNotSupported));
    try std.testing.expect(!denied.noNetwork("fs.test.test.open a file", error.NetworkDown));
}
