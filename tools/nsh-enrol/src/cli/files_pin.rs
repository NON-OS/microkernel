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

//! nsh-enrol files-pin --authority F [--authority F ...] --releases F
//!     [--revoked F ...]
//!
//! Prints the `--files-sha256` an `nsh` client gives with these files, in
//! the order given, which is the order it must name them in.

use super::args::Args;
use nsh_enrol::files::read;
use nsh_enrol::{files_pin, hex, Error};

pub fn run(a: &Args) -> Result<(), Error> {
    let authorities = a.all("authority");
    if authorities.is_empty() {
        return Err(Error::Usage("files-pin: at least one --authority".into()));
    }
    let names = authorities.into_iter().chain([a.one("releases")?]).chain(a.all("revoked"));
    let files = names.map(read).collect::<Result<Vec<_>, _>>()?;
    let refs: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();
    println!("files sha256 {}", hex::of(&files_pin(&refs)));
    Ok(())
}
