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

//! Read bounded verifier inputs from the filesystem.

use super::MAX_FILE;

/// A file from the file system, refused when it is not a regular file or is
/// larger than `MAX_FILE`.
pub fn read_file(path: &str) -> Result<Vec<u8>, String> {
    read_file_within(path, MAX_FILE)
}

/// `read_file` with another bound.
pub fn read_file_within(path: &str, max: u64) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(path).map_err(|e| read_error(path, e))?;
    if !meta.is_file() {
        return Err(format!("{path} is not a file"));
    }
    if meta.len() > max {
        return Err(format!("{path} is larger than {max} bytes"));
    }
    std::fs::read(path).map_err(|e| read_error(path, e))
}

/// Return the diagnostic for a named input absent from a reader.
pub fn missing_file(path: &str) -> String {
    format!("cannot read {path}: not found")
}

fn read_error(path: &str, error: std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::NotFound {
        missing_file(path)
    } else {
        format!("cannot read {path}: {error}")
    }
}
