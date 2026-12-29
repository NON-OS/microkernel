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

pub const OP_HEALTHCHECK: u16 = 0x0001;
pub const OP_WINDOW_OPEN: u16 = 0x0002;
pub const OP_WINDOW_CLOSE: u16 = 0x0003;
pub const OP_WINDOW_MOVE: u16 = 0x0004;
pub const OP_WINDOW_RESIZE: u16 = 0x0005;
pub const OP_WINDOW_FOCUS: u16 = 0x0006;
pub const OP_WINDOW_RAISE: u16 = 0x0007;
pub const OP_LIFECYCLE_SUBSCRIBE: u16 = 0x0008;
pub const OP_WINDOW_MINIMIZE: u16 = 0x0009;
pub const OP_WINDOW_RESTORE: u16 = 0x000A;
pub const OP_QUERY_TOPMOST: u16 = 0x000B;
pub const OP_ROUTE_FOCUS: u16 = 0x000C;
pub const OP_QUERY_FOCUS: u16 = 0x000D;
pub const OP_WINDOW_MAXIMIZE: u16 = 0x000E;
/// A window origin and size in one request: a drag of its left or top edge
/// moves and resizes it at once, never as two rects one after the other.
pub const OP_WINDOW_PLACE: u16 = 0x000F;
/// A popup over one of the windows of the caller, placed against it
/// (window/popup.rs).
pub const OP_POPUP_OPEN: u16 = 0x0010;
/// From the desktop shell only: the band at the foot of the screen that new
/// windows keep clear of, at scale 1 (u32); 0 clears it (state/bottom_band.rs).
pub const OP_BOTTOM_BAND_SET: u16 = 0x0011;
/// The band at the foot of the screen at scale 1 (u32), 0 when none is kept,
/// for an app sizing its first window to the work area.
pub const OP_BOTTOM_BAND: u16 = 0x0012;
/// From the desktop shell only: one process may take focus without a press,
/// once, within two seconds (server/handlers/focus_grant.rs).
pub const OP_FOCUS_GRANT: u16 = 0x0013;
/// From the process holding focus only: the open it is about to ask the shell
/// for is the person (server/handlers/focus_pass.rs).
pub const OP_FOCUS_PASS: u16 = 0x0014;
/// From the desktop shell only: OP_FOCUS_GRANT for an open another process
/// asked of it, held only on the pass of the holder.
pub const OP_FOCUS_GRANT_PASSED: u16 = 0x0015;
/// From the process holding focus only: the keys go to the running process
/// whose pid is the body (u32), once, as a grant does; for a window the person
/// is sent to, as a program asking Files for a file (server/handlers/focus_hand.rs).
pub const OP_FOCUS_HAND: u16 = 0x0016;
