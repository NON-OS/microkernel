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

//! File times: a file is born with all three, set_times moves access and
//! modification to the exact millisecond asked and leaves an unset one, and
//! a write after that moves modification again but never creation.

use std::fs::{self, File, FileTimes};
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PATH: &str = "/tmp/std_proof.times";

pub fn prove() -> Result<String, String> {
    let at = |ms: u64| UNIX_EPOCH + Duration::from_millis(ms);
    fs::write(PATH, b"t").map_err(|e| format!("write: {e}"))?;
    let born = fs::metadata(PATH).and_then(|m| m.created()).map_err(|e| format!("created: {e}"))?;
    let file = File::options().write(true).open(PATH).map_err(|e| format!("open: {e}"))?;
    let both = FileTimes::new().set_accessed(at(1_000_000)).set_modified(at(2_000_000));
    file.set_times(both).map_err(|e| format!("set_times: {e}"))?;
    let m = fs::metadata(PATH).map_err(|e| format!("metadata: {e}"))?;
    let got = (m.accessed().ok(), m.modified().ok());
    if got != (Some(at(1_000_000)), Some(at(2_000_000))) {
        return Err(format!("set both, read back {got:?}"));
    }
    file.set_modified(at(3_000_000)).map_err(|e| format!("set_modified: {e}"))?;
    let m = fs::metadata(PATH).map_err(|e| format!("metadata: {e}"))?;
    if m.accessed().ok() != Some(at(1_000_000)) || m.modified().ok() != Some(at(3_000_000)) {
        return Err("setting one time moved the other".into());
    }
    (&file).write_all(b"u").map_err(|e| format!("rewrite: {e}"))?;
    let m = fs::metadata(PATH).map_err(|e| format!("metadata: {e}"))?;
    let moved = m.modified().map_err(|e| format!("modified: {e}"))?;
    if moved <= at(3_000_000) || moved > SystemTime::now() + Duration::from_secs(1) {
        return Err(format!("a write left modified at {moved:?}"));
    }
    if m.created().ok() != Some(born) {
        return Err("a write moved the creation time".into());
    }
    fs::remove_file(PATH).map_err(|e| format!("remove: {e}"))?;
    Ok("created kept, accessed and modified set to the millisecond and moved by writes".into())
}
