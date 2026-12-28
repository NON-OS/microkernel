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

//! What the installer says on serial as it goes, so a walk driven by keys
//! waits for each screen and not for a clock, and a stop shows where it
//! stood: the boot it read, each screen it shows, the disk it chose, each
//! refusal with its reason, an Enter that did nothing and why, and whether
//! it holds the keyboard. No line holds a passphrase, a disk's serial or
//! the word typed for it, or any identifier.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_libc::slice::bytes::debug_line;

use super::format::bytes;
use super::state::{Screen, State};

/// What was last said, so each line comes once, when what it says changes.
#[derive(Default)]
pub struct Said {
    read: bool,
    screen: Option<Screen>,
    refusal: Option<String>,
}

/// The screen's place in the order a person meets them, and its name.
pub fn named(screen: Screen) -> (u8, &'static str) {
    match screen {
        Screen::Welcome => (1, "welcome"),
        Screen::Proofs => (2, "proofs"),
        Screen::Disks => (3, "disks"),
        Screen::Confirm => (4, "confirm"),
        Screen::Writing => (5, "writing"),
        Screen::Verifying => (6, "verifying"),
        Screen::Owner => (7, "tpm ownership"),
        Screen::Done => (8, "done"),
        Screen::Failed => (9, "stopped"),
    }
}

/// The lines `state` calls for that were not said yet.
pub fn lines(state: &State, said: &mut Said) -> Vec<String> {
    let mut out = Vec::new();
    if state.read && !said.read {
        said.read = true;
        out.push(match (&state.image, &state.notice) {
            (Some(_), _) => String::from("[INSTALL] boot read: the image to write is in memory\n"),
            (None, Some(why)) => format!("[INSTALL] boot read: no image to write: {why}\n"),
            (None, None) => String::from("[INSTALL] boot read: no image to write\n"),
        });
    }
    if said.screen != Some(state.screen) {
        said.screen = Some(state.screen);
        let (n, name) = named(state.screen);
        out.push(format!("[INSTALL] screen {n}: {name}\n"));
        if state.screen == Screen::Confirm {
            if let Some(d) = state.selected_disk() {
                let (row, rows) = (state.selected + 1, state.disks.len());
                out.push(format!(
                    "[INSTALL] disk chosen: {}, {}, row {row} of {rows}\n",
                    d.label(),
                    bytes(d.bytes())
                ));
            }
        }
    }
    let refusal = refused(state);
    if refusal != said.refusal {
        if let Some(why) = &refusal {
            out.push(format!("[INSTALL] refused: {why}\n"));
        }
        said.refusal = refusal;
    }
    out
}

/// Why nothing can start on the confirm screen, when that is so.
fn refused(state: &State) -> Option<String> {
    if state.screen != Screen::Confirm {
        return None;
    }
    let why = if state.removing() {
        state.removal.as_ref().and_then(|r| r.as_ref().err())
    } else {
        state.prepared.as_ref().and_then(|p| p.as_ref().err())
    };
    why.cloned()
}

/// The line for an Enter that left `state` as it was.
pub fn enter_did_nothing(state: &State) -> String {
    let why = match state.screen {
        Screen::Proofs if state.image.is_none() && !state.read => "this boot is still being read",
        Screen::Proofs if state.image.is_none() => "there is no image to write",
        Screen::Disks => match state.selected_disk() {
            None => "no disk is listed",
            Some(d) => d.fault.as_deref().unwrap_or("that row is not a disk to install to"),
        },
        Screen::Confirm if !state.ready() => "nothing can start on this disk, as said above",
        Screen::Confirm => "the word typed is not the one this screen asks for",
        _ => "this screen takes no Enter now",
    };
    format!("[INSTALL] Enter did nothing on {}: {why}\n", named(state.screen).1)
}

/// The line for the keyboard held, or let go, by the full-screen installer.
pub fn keyboard(was: bool, now: bool) -> Option<&'static str> {
    match (was, now) {
        (false, true) => Some("[INSTALL] keyboard: held\n"),
        (true, false) => Some("[INSTALL] keyboard: not held, asking for it again\n"),
        _ => None,
    }
}

pub fn say<S: AsRef<str>>(lines: &[S]) {
    for line in lines {
        let _ = debug_line(line.as_ref().as_bytes());
    }
}

/// One line that carries no line ending of its own.
pub fn say_line(line: &str) {
    say(&[format!("{line}\n")]);
}
