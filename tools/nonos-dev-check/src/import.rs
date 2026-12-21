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

//! A folder published on another machine, checked on the host as
//! `nonos dev import` checks it on the machine: the sealed listing under
//! out/ must read as a listing of the app, signed by the key it names, and
//! the program, trailer and receipt beside it must pass the release check
//! (nonos_dev_release_check). Run on the copy before it goes to the second
//! machine, it says whether the files crossed whole.

use std::fs;
use std::path::Path;

use nonos_dev::layout;
use nonos_dev_release_check::{check, listed, sentence, Checked, UNLISTED};

/// What an import of the folder will list: the key and what the check hands
/// the enrol.
pub struct Importable {
    pub publisher: [u8; 32],
    pub checked: Checked,
}

/// The folder `dir` checked as the import of the app named by its last part.
pub fn check_import(dir: &Path) -> Result<Importable, String> {
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let read =
        |rel: String| fs::read(dir.join(&rel)).map_err(|_| format!("{name}/{rel} cannot be read."));
    let index = read(layout::listing(name))?;
    let l = listed(&index, name).ok_or_else(|| String::from(UNLISTED))?;
    let program = read(layout::program(name))?;
    let trailer = read(layout::trailer(name))?;
    let receipt = read(layout::receipt(name))?;
    let checked = check(&l.release(), &program, &trailer, &receipt).map_err(|r| sentence(&r))?;
    Ok(Importable { publisher: l.publisher, checked })
}

/// The key as the Terminal and the Marketplace window show it: the first
/// eight bytes of its id, in hex.
pub fn key_id(publisher: &[u8; 32]) -> String {
    nonos_dev_listing::key_id(publisher)[..8].iter().map(|b| format!("{b:02x}")).collect()
}
