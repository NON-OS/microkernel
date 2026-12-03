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

//! The shell behind a terminal over the real session, as nsh.front wires
//! it: the client's raw keys reach the line editor, which echoes and draws
//! them back sealed; a WINDOW sizes it; a command is recorded once, whole,
//! before its output; the keys that made it are drawn, never recorded as
//! commands.

mod controls;
mod echo;
mod probe;
mod wired;
mod wired_act;

use nonos_shell_proofs::screen::Screen;

/// What the client's terminal shows after drawing every byte it was sent,
/// and anything drawn that a terminal would act on unasked.
fn screen(drawn: &[u8]) -> (Vec<String>, Vec<String>) {
    let mut s = Screen::new(60, 20);
    s.feed(drawn);
    (s.shown(), s.stray.clone())
}

fn holds(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}
