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

//! The records of the std runner: one line each, on a descriptor kept apart
//! from standard output, so a test that closes its streams does not take
//! the records with it (as the libc-test runner keeps them). A name is
//! printed with its spaces and colons as underscores, so the verdict lines
//! read as libc-test lines do (tools/nonos_libc_compare/parse.py).

const std = @import("std");
const c = std.c;

var fd: c.fd_t = 1;

/// Keep a copy of standard output for the records.
pub fn start() void {
    const copy = c.dup(1);
    if (copy >= 0) fd = copy;
}

/// Write one record, on a line of its own; a record that cannot be written
/// ends the runner, since a run whose results are lost proves nothing.
pub fn record(comptime format: []const u8, args: anytype) void {
    var buf: [1024]u8 = undefined;
    buf[0] = '\n';
    const line = std.fmt.bufPrint(buf[1..], format ++ "\n", args) catch c._exit(2);
    var rest: []const u8 = buf[0 .. line.len + 1];
    while (rest.len != 0) {
        const n = c.write(fd, rest.ptr, rest.len);
        if (n <= 0) c._exit(2);
        rest = rest[@intCast(n)..];
    }
}

/// The name of a test as the records print it.
pub fn name(raw: []const u8, buf: []u8) []const u8 {
    const n = @min(raw.len, buf.len);
    for (raw[0..n], buf[0..n]) |ch, *o| o.* = switch (ch) {
        ' ', '\t', ':' => '_',
        else => ch,
    };
    return buf[0..n];
}
