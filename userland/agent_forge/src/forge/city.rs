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

//! A shipped run keeps its log for the city: `log.nevl` copied whole into
//! the city folder (`/home/.city` on NONOS, which
//! `userland/capsule_city/src/city/recordings.rs` lists), named by the hash
//! of the package it shipped. A file already there is never overwritten, and
//! a log over the limit the city reads is refused, never cut.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use super::config::Config;

/// The largest log the city opens: `MAX_LOG` of
/// `userland/capsule_city/src/city/recordings.rs`.
pub const CITY_LOG_LIMIT: u64 = 64 * 1024 * 1024;

/// What became of the log of a shipped run.
#[derive(Debug, PartialEq, Eq)]
pub enum Kept {
    /// Written whole at this path.
    Written(PathBuf),
    /// A file of that name was there already, and is left as it was.
    Taken(PathBuf),
    /// The log has this many bytes, over `CITY_LOG_LIMIT`; nothing is written.
    TooBig(u64),
}

/// Copies `dir/log.nevl` into `city` as `<package hex>.nevl`.
pub fn keep(dir: &Path, city: &Path, package: [u8; 32]) -> io::Result<Kept> {
    let log = File::open(dir.join("log.nevl"))?;
    let size = log.metadata()?.len();
    let mut bytes = Vec::new();
    log.take(CITY_LOG_LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > CITY_LOG_LIMIT {
        return Ok(Kept::TooBig(size));
    }
    fs::create_dir_all(city)?;
    let name: String = package.iter().map(|b| format!("{b:02x}")).collect();
    let to = city.join(format!("{name}.nevl"));
    let mut file = match OpenOptions::new().write(true).create_new(true).open(&to) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Ok(Kept::Taken(to)),
        Err(e) => return Err(e),
    };
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(Kept::Written(to))
}

/// Keeps the log of a run that shipped `package` when the run names a city,
/// and tells the watcher what became of it. The run has shipped either way,
/// so a log the city cannot take is told, not raised.
pub(super) fn offer(cfg: &Config, dir: &Path, package: [u8; 32]) {
    let Some(city) = &cfg.city else { return };
    cfg.tell(&match keep(dir, city, package) {
        Ok(Kept::Written(to)) => format!("the city keeps this run at {}", to.display()),
        Ok(Kept::Taken(to)) => format!("the city already holds {}; left as it was", to.display()),
        Ok(Kept::TooBig(n)) => format!("the log has {n} bytes, over what the city reads"),
        Err(e) => format!("the city could not keep this run: {e}"),
    });
}
