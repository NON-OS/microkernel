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

//! An app published on another machine and imported here (import.rs): its
//! folder holds the four files that machine wrote under out/ (the program,
//! its trailer, the quoted receipt and the sealed index) and no start tag
//! of this machine. The listing is read and verified, and the three files
//! checked against it (nonos_dev_release_check), every time: before the
//! enrol is asked (term/terminal/release_start.rs) and before each start
//! (start_release.rs), so the bytes started are the bytes checked.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{read_file, stat};
use nonos_dev::layout;
use nonos_dev_release_check::{check, listed, sentence, Checked};

use super::super::fs::pid;
use super::app::PROGRAM_MAX;
use super::installed::home_of;
use crate::term::state::State;

/// The most a sealed one-entry index takes.
pub(super) const LISTING_MAX: u32 = 32 << 10;
/// The most the trailer and the receipt take.
const TRAILER_MAX: u32 = 4 << 10;
const RECEIPT_MAX: u32 = 64 << 10;

/// The files of an imported app, checked: the program as read, the key of
/// the listing they were checked under, and what the check handed back.
pub struct Imported {
    pub program: Vec<u8>,
    pub publisher: [u8; 32],
    pub checked: Checked,
}

fn at(dir: &[u8], rel: &str) -> Vec<u8> {
    let mut p = dir.to_vec();
    p.push(b'/');
    p.extend_from_slice(rel.as_bytes());
    p
}

/// Whether the app folder `dir` holds an imported listing and no start
/// tag of this machine: a folder built here always starts as built here.
pub(super) fn imported(owner: u32, dir: &[u8], name: &str) -> bool {
    let file = |rel: &str| matches!(stat(owner, &at(dir, rel)), Ok((_, false)));
    file(&layout::listing(name)) && !file(&layout::start_tag(name))
}

/// The files of `name` in `dir` checked against its listing, or the
/// sentence of the refusal.
pub(super) fn checked(owner: u32, dir: &[u8], name: &str) -> Result<Imported, String> {
    let read = |rel: &str, max: u32| {
        read_file(owner, &at(dir, rel), max).map_err(|_| format!("{name}/{rel} cannot be read."))
    };
    let index = read(&layout::listing(name), LISTING_MAX)?;
    let Some(l) = listed(&index, name) else {
        return Err(String::from(
            "The listing does not read, or is not signed by the key it names. Nothing was enrolled.",
        ));
    };
    let program = read(&layout::program(name), PROGRAM_MAX)?;
    let trailer = read(&layout::trailer(name), TRAILER_MAX)?;
    let receipt = read(&layout::receipt(name), RECEIPT_MAX)?;
    let checked = check(&l.release(), &program, &trailer, &receipt).map_err(|r| sentence(&r))?;
    Ok(Imported { program, publisher: l.publisher, checked })
}

/// Whether `name` in the folder the store starts apps from is imported.
pub fn imported_home(state: &mut State, name: &str) -> bool {
    imported(pid(state), home_of(name).as_bytes(), name)
}

/// The files of `name` in the folder the store starts apps from, checked.
pub fn checked_home(state: &mut State, name: &str) -> Result<Imported, String> {
    checked(pid(state), home_of(name).as_bytes(), name)
}
