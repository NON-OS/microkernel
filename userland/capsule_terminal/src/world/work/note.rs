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

//! The lines of the world on the debug log for its newer parts: the apps open
//! that light the hotel, the steps through the door, and the street
//! refits, so a capture shows what the window did.

use alloc::format;

/// A line when the count of apps open changes: what lights the hotel.
pub fn apps(open: u8) {
    let line = format!("[WORLD] apps open {open}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// A line when the list of the desktop shell could not be read, and why.
pub fn apps_unread(why: &str) {
    let line = format!("[WORLD] apps not read: {why}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// A line as a step through the door starts: into the console or out.
pub fn door(entering: bool) {
    let way = if entering { "into the console" } else { "out to the street" };
    let line = format!("[WORLD] stepping {way}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// A line as the step ends, with what is now in front.
pub fn door_done(entering: bool) {
    let front = if entering { "the shell" } else { "the street" };
    let line = format!("[WORLD] stepped: {front} in front\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// A line when the street is made again for a new size.
pub fn refit(cols: usize, rows: usize) {
    let line = format!("[WORLD] street fitted to {cols}x{rows}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// A line when the count of jobs running in this tab changes: what works
/// the jobs board.
pub fn jobs(running: u8) {
    let line = format!("[WORLD] jobs running {running}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// A line when the state changes of the anonymity network: what the antenna
/// beacon shows.
pub fn net(state: u8) {
    let said = ["its client not answering", "up, no gateway yet", "holding a gateway"];
    let line = format!("[WORLD] mixnet {}\n", said[(state as usize).min(2)]);
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}
