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

//! The folder `nonos dev new NAME LANGUAGE` writes, decided before any of it
//! is written: the files of the template with NAME in place of PLACEHOLDER,
//! or the reason the manifest that would come of it is refused. A name the
//! manifest refuses therefore writes nothing, and the Terminal is left only
//! to make the folders and write the bytes.

use alloc::string::String;
use alloc::vec::Vec;

use crate::template::{template, PLACEHOLDER};
use crate::{parse, Language, Refused, Why};

/// The path and the text of each file of a new app `name` in `language`,
/// its manifest first read as `nonos dev` reads it.
pub fn scaffold(name: &str, language: Language) -> Result<Vec<(&'static str, String)>, Refused> {
    let files: Vec<(&'static str, String)> = template(language)
        .iter()
        .map(|(path, text)| (*path, text.replace(PLACEHOLDER, name)))
        .collect();
    let manifest = files.iter().find(|(path, _)| *path == "app.manifest");
    match manifest.map(|(_, text)| parse(text.as_bytes())) {
        Some(Ok(m)) if m.name == name && m.language == language => Ok(files),
        Some(Err(why)) => Err(why),
        // The name read back is another, or the template has no manifest:
        // NAME carried text past the name line, which nothing may write.
        _ => Err(Refused { why: Why::BadName, line: 0 }),
    }
}
