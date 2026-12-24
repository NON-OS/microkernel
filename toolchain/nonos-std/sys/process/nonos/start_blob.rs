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

//! The start blob a child reads, and the arguments of a Command as std lists them.

use crate::ffi::{OsStr, OsString};
use crate::fmt;
use crate::io;
use crate::path::Path;

use super::calls::{refusal, E2BIG};
use super::command::Command;
use super::limits::{ARGV_MAX, ARGV_WORDS};

impl Command {
    pub(super) fn start_blob(&self) -> io::Result<Vec<u8>> {
        let cwd = match &self.cwd {
            Some(dir) => crate::sys::pal::cwd::absolute(Path::new(dir)),
            None => crate::sys::pal::cwd::get(),
        };
        let mut words: Vec<Vec<u8>> = Vec::new();
        words.push(b"\x01nonos-start/1".to_vec());
        let mut w = b"cwd=".to_vec();
        w.extend_from_slice(cwd.as_os_str().as_encoded_bytes());
        words.push(w);
        for (k, v) in self.env.capture() {
            let mut w = b"env=".to_vec();
            w.extend_from_slice(k.as_encoded_bytes());
            w.push(b'=');
            w.extend_from_slice(v.as_encoded_bytes());
            words.push(w);
        }
        words.push(b"\x01".to_vec());
        for a in &self.args {
            words.push(a.as_encoded_bytes().to_vec());
        }
        if words.iter().any(|w| w.contains(&0)) {
            return Err(io::const_error!(io::ErrorKind::InvalidInput, "argument holds a NUL byte"));
        }
        // E2BIG before the call, as the kernel answers: cargo then passes
        // its arguments in a file.
        let blob = words.join(&0u8);
        if words.len() > ARGV_WORDS || blob.len() > ARGV_MAX {
            return Err(refusal(E2BIG));
        }
        Ok(blob)
    }
}

pub struct CommandArgs<'a> {
    pub(super) iter: crate::slice::Iter<'a, OsString>,
}

impl<'a> Iterator for CommandArgs<'a> {
    type Item = &'a OsStr;
    fn next(&mut self) -> Option<&'a OsStr> {
        self.iter.next().map(|os| &**os)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'a> ExactSizeIterator for CommandArgs<'a> {
    fn len(&self) -> usize {
        self.iter.len()
    }
    fn is_empty(&self) -> bool {
        self.iter.is_empty()
    }
}

impl<'a> fmt::Debug for CommandArgs<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter.clone()).finish()
    }
}
