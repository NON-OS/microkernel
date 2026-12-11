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
//! A log on disk: resumed if it is there, created if not, and written back
//! whole through a temporary file so a crash never leaves half a log.

use std::fs;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

use nonos_eventlog::{LogHeader, LogWriter};

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn random_id() -> Result<[u8; 16], String> {
    let mut id = [0u8; 16];
    fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut id))
        .map_err(|e| format!("/dev/urandom: {e}"))?;
    Ok(id)
}

/// The log at `path`, checked, or a new one starting at `start_ms`.
pub fn open(path: &str, start_ms: u64) -> Result<LogWriter, String> {
    match fs::read(path) {
        Ok(bytes) => LogWriter::resume(bytes).map_err(|e| format!("{path}: {e:?}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Ok(LogWriter::new(LogHeader { log_id: random_id()?, start_ms }))
        }
        Err(e) => Err(format!("{path}: {e}")),
    }
}

/// Seals what was appended and writes the log back.
pub fn save(path: &str, mut log: LogWriter) -> Result<LogWriter, String> {
    log.seal().map_err(|e| format!("seal: {e:?}"))?;
    let tmp = format!("{path}.tmp");
    fs::write(&tmp, log.bytes()).map_err(|e| format!("{tmp}: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("{path}: {e}"))?;
    Ok(log)
}

/// Milliseconds since the start of the log, for a wall-clock `at_ms`.
pub fn since_start(log: &LogWriter, at_ms: u64) -> u64 {
    let start = nonos_eventlog::LogHeader::decode(log.bytes()).map_or(0, |h| h.start_ms);
    at_ms.saturating_sub(start)
}
