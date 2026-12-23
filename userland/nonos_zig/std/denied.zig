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

//! A test of std's Io.net that fails because this tool holds no Network
//! permission: the C library answers its socket calls with ENETDOWN, as
//! for a network that is not there, and Zig names that NetworkDown. The
//! runner records such a test as a SKIP with that reason, never as a FAIL;
//! any other failure of the same test, and every other test, stays as it
//! is.

const std = @import("std");

/// Why the runner skips such a test, as its SKIP record says.
pub const reason = "no network permission for this tool";

/// Whether test `name` failed with `err` only for want of the network.
pub fn noNetwork(name: []const u8, err: anyerror) bool {
    if (!std.mem.startsWith(u8, name, "Io.net.")) return false;
    return err == error.NetworkDown or err == error.AccessDenied or err == error.PermissionDenied;
}
