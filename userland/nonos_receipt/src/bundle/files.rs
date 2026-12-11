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
//! The files an attachment carries. A source or proofs attachment is every
//! file in path byte order, each `text path | u32 len | bytes`; a test file
//! attachment is one `text path` and the bytes of the file to the end.

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{Error, Place};
use crate::read::Reader;
use crate::write::Writer;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct File {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// Every file of a source or proofs attachment, each path after the one
/// before it in byte order, so none repeats.
pub fn read_files(body: &[u8], kind: u16) -> Result<Vec<File>, Error> {
    let mut r = Reader::new(body, Place::Attachment(kind));
    let mut out: Vec<File> = Vec::new();
    while !r.done() {
        let path = r.text("path")?;
        let len = usize::try_from(r.u32("len")?)
            .map_err(|_| Error::CutShort { at: Place::Attachment(kind), field: "bytes" })?;
        let bytes = r.take(len, "bytes")?.to_vec();
        if out.last().is_some_and(|f| f.path.as_bytes() >= path.as_bytes()) {
            return Err(Error::PathOrder { kind });
        }
        out.push(File { path, bytes });
    }
    Ok(out)
}

pub fn write_files(files: &[File], kind: u16) -> Result<Vec<u8>, Error> {
    let mut w = Writer::new(Place::Attachment(kind));
    for (i, f) in files.iter().enumerate() {
        let earlier = i.checked_sub(1).and_then(|j| files.get(j));
        if earlier.is_some_and(|e| e.path.as_bytes() >= f.path.as_bytes()) {
            return Err(Error::PathOrder { kind });
        }
        w.text(&f.path, "path")?;
        let len = u32::try_from(f.bytes.len());
        w.u32(len.map_err(|_| Error::TooLong { at: Place::Attachment(kind), field: "bytes" })?);
        w.put(&f.bytes);
    }
    Ok(w.out)
}

/// A test file attachment: its path, then its bytes to the end.
pub fn read_test_file(body: &[u8], kind: u16) -> Result<File, Error> {
    let mut r = Reader::new(body, Place::Attachment(kind));
    let path = r.text("path")?;
    Ok(File { path, bytes: r.rest().to_vec() })
}

pub fn write_test_file(f: &File, kind: u16) -> Result<Vec<u8>, Error> {
    let mut w = Writer::new(Place::Attachment(kind));
    w.text(&f.path, "path")?;
    w.put(&f.bytes);
    Ok(w.out)
}
