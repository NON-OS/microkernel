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

//! What the passphrase editor says to a screen reader: that it opened and
//! which keys it takes, and whether Tab now shows the passphrase or hides it.
//! The words are fixed text, never what was typed: `say_pass` takes only
//! words known when the program was built, so a typed passphrase cannot
//! reach the log by this path.

use nonos_app_skeleton::log_line::{say, Line};

/// Said when the editor opens for a secured network.
pub const OPENED: &[u8] = b"passphrase: type it, Tab shows it, Enter joins, Escape cancels";
/// Said when Tab shows the passphrase as typed.
pub const SHOWN: &[u8] = b"passphrase shown as typed";
/// Said when Tab hides the passphrase again behind stars.
pub const HIDDEN: &[u8] = b"passphrase hidden";

/// The words for the passphrase now shown, or now hidden.
pub fn shown_words(shown: bool) -> &'static [u8] {
    if shown {
        SHOWN
    } else {
        HIDDEN
    }
}

/// `[SETTINGS] Wi-Fi: <words>`, the line the page says.
pub fn line(words: &'static [u8]) -> Line {
    Line::new(b"SETTINGS").text(b"Wi-Fi: ").text(words)
}

/// Say `words` on the log, where a screen reader hears it.
pub fn say_pass(words: &'static [u8]) {
    let _ = say(&line(words));
}
