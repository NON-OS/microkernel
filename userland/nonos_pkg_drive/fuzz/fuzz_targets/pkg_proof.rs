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

//! The walk of MkDriveProof over any device: the first 4096 bytes of the input are the
//! kept header and all of it is the device, as the kernel hands both to the
//! reader. The path of the first entry is walked a piece at a time into its proof
//! digest. Whatever the bytes, the walk ends in a digest or a refusal, never
//! a panic, and never feeds the proof a piece of the wrong length.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::proof::{FileProof, PIECE_BYTES};
use nonos_pkg_drive::reader::{Drive, Sectors};
use nonos_pkg_drive::Error;

struct Dev<'a>(&'a [u8]);

impl Sectors for Dev<'_> {
    const MAX_BYTES: usize = 32 * 1024;
    fn read(&self, lba: u64, out: &mut [u8]) -> Result<(), Error> {
        let at = usize::try_from(lba * 512).map_err(|_| Error::Range)?;
        let src = self.0.get(at..at + out.len()).ok_or(Error::Range)?;
        out.copy_from_slice(src);
        Ok(())
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() < HEADER_BYTES {
        return;
    }
    let Ok(mut d) = Drive::from_kept_header(Dev(data), data.len() as u64, &data[..HEADER_BYTES], 0) else {
        return;
    };
    let Ok(first) = d.table.entry(0) else { return };
    let path = first.path.to_vec();
    let Some(span) = d.file(&path) else { return };
    if span.size > 1 << 24 {
        return;
    }
    let mut proof = FileProof::new(&path, d.header.serial, span.size);
    let mut piece = vec![0u8; PIECE_BYTES];
    let mut off = 0;
    while off < span.size {
        let want = (span.size - off).min(PIECE_BYTES as u64) as usize;
        match d.read_at(span, off, &mut piece[..want]) {
            Ok(got) if got == want => assert!(proof.piece(&piece[..want])),
            _ => return,
        }
        off += want as u64;
    }
    assert!(proof.done().is_some());
});
