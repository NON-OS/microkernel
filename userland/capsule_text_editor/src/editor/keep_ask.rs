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

//! What the Editor says while Files is asked to keep the file it saved
//! (nonos_pick_wire's keep ask): the person says yes or no in Files, and
//! the Editor only hears how it went. Nothing here keeps a file.

use nonos_pick_wire::{
    kept_of, says, E_BUSY, E_FULL, E_NAME, E_NOPICK, E_REFUSED, E_SHUT, P_OK, WAITING,
};

pub const ASKED: &[u8] = b"saved; say yes in Files to keep it after power off";
pub const KEPT: &[u8] = b"saved and kept: it will be here after power off";
pub const SAID_NO: &[u8] = b"saved, not kept: Files was told no";
pub const NO_FILES: &[u8] = b"saved, not kept: open Files, then choose Save and Keep again";
pub const FILES_GONE: &[u8] = b"saved, not kept: Files let the ask go before it was answered";
pub const FILES_BUSY: &[u8] = b"saved, not kept: Files is answering another program; ask again";
pub const NO_NAME: &[u8] = b"give the file a name with Save As first, then Save and Keep";
pub const LONG_PATH: &[u8] =
    b"saved, not kept: Files keeps a path of plain ASCII names, at most 96 characters";
pub const FULL: &[u8] =
    b"saved, not kept: the room for kept files is full, and a copy kept before is as it was";
pub const SHUT: &[u8] =
    b"Keeping is shut: this computer was started so that nothing is kept after power off";
pub const ALREADY: &[u8] = b"Files is asking the person already: answer there first";

/// How often Files is asked whether the person has answered.
pub const POLL_MS: u64 = 500;

/// An answer from Files: its status, its body, and the pid it came from.
pub type Answer = (u8, alloc::vec::Vec<u8>, u32);

/// What Files said to the ask: the pid of the Files that shows it to the
/// person, or the words the Editor says instead.
pub fn asked(answer: Option<Answer>) -> Result<u32, &'static [u8]> {
    match answer {
        None => Err(NO_FILES),
        Some((P_OK, _, files)) => Ok(files),
        Some((E_NAME, ..)) => Err(LONG_PATH),
        Some((E_BUSY, ..)) => Err(FILES_BUSY),
        Some((st, ..)) => Err(says(st).as_bytes()),
    }
}

/// What Files said when asked how the ask went: None while the person has
/// not answered, or the words the Editor says once they have.
pub fn heard(answer: Option<Answer>, files: u32) -> Option<&'static [u8]> {
    let Some((status, body, _)) = answer.filter(|a| a.2 == files) else {
        return Some(FILES_GONE);
    };
    Some(match status {
        P_OK if body == [WAITING] => return None,
        P_OK if kept_of(&body) => KEPT,
        E_REFUSED => SAID_NO,
        E_NOPICK => FILES_GONE,
        E_FULL => FULL,
        E_SHUT => SHUT,
        st => says(st).as_bytes(),
    })
}
