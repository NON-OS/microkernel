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

// The times a caller sets with File::set_times or fs::set_times, and their
// wire form: unix milliseconds, or TIME_OMIT for a time left as it is. The
// store keeps times as milliseconds since 1970, so a time before then, or one
// too far ahead to count in milliseconds, is refused rather than wrapped.

use crate::io;
use crate::sys::fs::nonos::transport::TIME_OMIT;
use crate::sys::time::{SystemTime, UNIX_EPOCH};

#[derive(Copy, Clone, Debug, Default)]
pub struct FileTimes {
    accessed: Option<SystemTime>,
    modified: Option<SystemTime>,
}

impl FileTimes {
    pub fn set_accessed(&mut self, t: SystemTime) {
        self.accessed = Some(t);
    }
    pub fn set_modified(&mut self, t: SystemTime) {
        self.modified = Some(t);
    }

    /// The access then modification time, each as the word of the store.
    pub(crate) fn words(&self) -> io::Result<[u64; 2]> {
        Ok([word(self.accessed)?, word(self.modified)?])
    }
}

fn word(t: Option<SystemTime>) -> io::Result<u64> {
    let Some(t) = t else { return Ok(TIME_OMIT) };
    let since = t.sub_time(&UNIX_EPOCH).map_err(|_| {
        io::const_error!(io::ErrorKind::InvalidInput, "the store keeps no file time before 1970")
    })?;
    u64::try_from(since.as_millis())
        .ok()
        .filter(|&ms| ms != TIME_OMIT)
        .ok_or(io::const_error!(io::ErrorKind::InvalidInput, "a file time past what the store can count"))
}
