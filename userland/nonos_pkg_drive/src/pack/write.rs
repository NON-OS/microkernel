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

//! A whole image: the data streamed a chunk at a time, then the digests, the
//! group list, the table and the header written in front of it.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};

use crate::digest;
use crate::header::{Header, Role};
use crate::layout::{ALIGN, CHUNK_BYTES, DIGEST_BYTES, LABEL_BYTES};

use super::chunker::Chunker;
use super::header_out::encode;
use super::item::{Item, Source};
use super::plan::plan;

fn bad(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why.to_string())
}

/// `items` must be sorted by path with no two alike; the parse rules
/// (table_check.rs) are checked on the table of the image before it is
/// written, so no image this writes is one a reader refuses.
/// `serial` must be above the last image for this drive, or readers that
/// hold its floor refuse the new one.
pub fn pack<W: Write + Seek>(
    items: &[(Vec<u8>, Item)],
    role: Role,
    label: &str,
    serial: u64,
    mut out: W,
) -> io::Result<Header> {
    if label.len() > LABEL_BYTES {
        return Err(bad("the label is longer than 32 bytes"));
    }
    let p = plan(items);
    out.seek(SeekFrom::Start(p.data_off))?;
    let mut c = Chunker::new(&mut out);
    for ((_, item), off) in items.iter().zip(&p.offsets) {
        if let (Item::File { source, .. }, Some(off)) = (item, off) {
            c.pad_to(*off)?;
            copy(source, &mut c)?;
        }
    }
    let digests = c.finish()?;
    let groups: Vec<u8> = digests.chunks(CHUNK_BYTES as usize).flat_map(digest::group).collect();
    debug_assert_eq!(groups.len() as u64, p.groups * DIGEST_BYTES as u64);
    let mut label_bytes = [0u8; LABEL_BYTES];
    label_bytes[..label.len()].copy_from_slice(label.as_bytes());
    let h = Header {
        role,
        table_off: p.table_off,
        table_bytes: p.table.len() as u64,
        groups_off: p.groups_off,
        groups: p.groups,
        digests_off: p.digests_off,
        data_off: p.data_off,
        data_bytes: p.data_bytes,
        image_bytes: p.data_off + p.data_bytes,
        table_digest: digest::table(&p.table),
        groups_digest: digest::groups(&groups),
        label: label_bytes,
        serial,
    };
    let head = encode(&h);
    let parsed = Header::parse(&head).map_err(|_| bad("the planned header is not one a reader takes"))?;
    crate::table::Table::check(&parsed, p.table.clone()).map_err(|e| bad(&format!("the table: {e:?}")))?;
    for (at, bytes) in [(0, &head[..]), (p.table_off, &p.table), (p.groups_off, &groups), (p.digests_off, &digests)] {
        out.seek(SeekFrom::Start(at))?;
        out.write_all(bytes)?;
    }
    // The file ends on a whole 4096 bytes, so a disk made of it has no part
    // sector: the tail of the last chunk is read as whole sectors.
    let end = h.image_bytes.div_ceil(ALIGN) * ALIGN;
    if end > h.image_bytes {
        out.seek(SeekFrom::Start(end - 1))?;
        out.write_all(&[0])?;
    }
    out.flush()?;
    Ok(h)
}

fn copy<W: Write>(source: &Source, c: &mut Chunker<W>) -> io::Result<()> {
    match source {
        Source::Bytes(b) => c.push(b),
        Source::Path(path, size) => {
            let mut f = File::open(path)?;
            let mut buf = vec![0u8; 1 << 20];
            let mut left = *size;
            while left > 0 {
                let want = buf.len().min(left as usize);
                let n = f.read(&mut buf[..want])?;
                if n == 0 {
                    return Err(bad("a file shorter than when it was listed"));
                }
                c.push(&buf[..n])?;
                left -= n as u64;
            }
            if f.read(&mut [0u8; 1])? != 0 {
                return Err(bad("a file longer than when it was listed"));
            }
            Ok(())
        }
    }
}
