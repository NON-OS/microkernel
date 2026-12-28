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

//! The test runner of the Zig std suite on NONOS (zig test --test-runner):
//! the tests of builtin.test_functions in order, each set up as the Zig
//! runner sets it up, with RUN, PASS, FAIL, CRASH, SKIP and SUMMARY records
//! in the shape of the libc-test runner (userland/nonos_musl/test/runner.c).
//! zig-std runs from the first test, zig-std N from test N, and zig-std
//! resume from where /tmp/zig-std.at stands: a test that was running when
//! the process ended, or was stopped, is a CRASH, and the run goes on after
//! it. A batch stops after 240 s, at a test boundary, for the next resume.

const std = @import("std");
const builtin = @import("builtin");
const testing = std.testing;
const hooks = @import("hooks.zig");
const out = @import("out.zig");
const place = @import("place.zig");
/// The rule for a missing Network, public so cases.zig can hold it.
pub const denied = @import("denied.zig");

comptime {
    if (builtin.fuzz) @compileError("the std runner runs no fuzzing build");
}

pub const std_options: std.Options = .{ .logFn = hooks.log };
pub const fuzz = hooks.fuzz;

/// The length of a batch, 240 s, or ZIG_STD_BATCH seconds where set.
fn batchSeconds() i64 {
    const v = std.c.getenv("ZIG_STD_BATCH") orelse return 240;
    return std.fmt.parseUnsigned(u32, std.mem.span(v), 10) catch 240;
}

fn now() i64 {
    var ts: std.c.timespec = undefined;
    _ = std.c.clock_gettime(.MONOTONIC, &ts);
    return ts.sec;
}

fn verdict(name: []const u8, err: ?anyerror, logged: u32) enum { pass, fail, skip, no_network } {
    const e = err orelse return if (logged == 0) .pass else .fail;
    if (e == error.SkipZigTest) return .skip;
    return if (denied.noNetwork(name, e)) .no_network else .fail;
}

pub fn main(init: std.process.Init.Minimal) void {
    const tests = builtin.test_functions;
    const n: u32 = @intCast(tests.len);
    out.start();
    var fba_buf: [8192]u8 = undefined;
    var fba: std.heap.FixedBufferAllocator = .init(&fba_buf);
    const args = init.args.toSlice(fba.allocator()) catch &.{};
    const arg: ?[]const u8 = if (args.len > 1) args[1] else null;
    if (arg != null and std.mem.eql(u8, arg.?, "resume") and place.done()) {
        // The summary the mark keeps, said again: the run that said it may
        // have ended past its share of the serial console.
        var kept: [128]u8 = undefined;
        out.record("{s}", .{place.keptSummary(&kept)});
        return;
    }
    var p = place.begin(arg, tests);
    place.enter();
    const batch = now();
    const limit = batchSeconds();
    const from = p.at;
    var buf: [256]u8 = undefined;
    while (p.at < n) : (p.at += 1) {
        const t = tests[p.at];
        const name = out.name(t.name, &buf);
        if (p.at > from and now() - batch >= limit) {
            p.state = 'n';
            place.mark(p);
            out.record("BATCH stops before {d} {s}: run zig-std resume", .{ p.at, name });
            return;
        }
        out.record("RUN {d} {s}", .{ p.at, name });
        p.state = 'r';
        place.mark(p);
        testing.allocator_instance = .init(std.heap.page_allocator, .{ .canary = 0xc3a701ba, .check_write_after_free = true });
        testing.io_instance = .init(testing.allocator, .{ .argv0 = .init(init.args), .environ = init.environ });
        testing.log_level = .warn;
        testing.environ = init.environ;
        hooks.errors_logged = 0;
        const err: ?anyerror = if (t.func()) |_| null else |e| e;
        const logged = hooks.errors_logged;
        testing.io_instance.deinit();
        const leaked = testing.allocator_instance.deinit() != 0;
        switch (verdict(t.name, err, logged)) {
            .skip => {
                p.counts.skip += 1;
                out.record("SKIP {s}", .{name});
            },
            .no_network => {
                p.counts.skip += 1;
                out.record("SKIP {s} ({s})", .{ name, denied.reason });
            },
            .pass => if (leaked) {
                p.counts.fail += 1;
                out.record("FAIL {s} (leaked memory)", .{name});
            } else {
                p.counts.pass += 1;
                out.record("PASS {s}", .{name});
            },
            .fail => {
                p.counts.fail += 1;
                out.record("FAIL {s} ({s})", .{ name, if (err) |e| @errorName(e) else "an error was logged" });
            },
        }
    }
    const k = p.counts;
    var sum: [128]u8 = undefined;
    const line = std.fmt.bufPrint(&sum, "SUMMARY total {d} pass {d} fail {d} crash {d} timeout 0 skip {d}", .{ n, k.pass, k.fail, k.crash, k.skip }) catch unreachable;
    out.record("{s}", .{line});
    p.state = 'd';
    place.mark(p);
    place.finish(line);
    if (k.fail + k.crash != 0) std.process.exit(1);
}
