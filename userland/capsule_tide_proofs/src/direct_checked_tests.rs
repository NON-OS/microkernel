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
//! The direct reader checks over a file in memory: a file that is its
//! catalogue reads back byte for byte at any offset and length; a file
//! that is not is refused at open; a byte changed on the disk after the open
//! fails every read of its block and no other; and a refused fill is the
//! the errno of kernel, passed on.

use crate::blocks::BLOCK;
use crate::checked::{Checked, Fail, Source};
use nonos_hash::sha256;
use std::cell::RefCell;
use std::rc::Rc;

/// The bytes of the disk, shared with the test so they can change after open.
type Bytes = Rc<RefCell<Vec<u8>>>;

pub(crate) struct Disk {
    file: Bytes,
    buf: Vec<u8>,
    refuse: Option<i64>,
}

impl Source for Disk {
    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), i64> {
        if let Some(e) = self.refuse {
            return Err(e);
        }
        let file = self.file.borrow();
        assert_eq!(bytes, file.len() as u64, "the import is named by its length");
        let (at, len) = (at as usize, len as usize);
        self.buf.clear();
        self.buf.extend_from_slice(&file[at..at + len]);
        Ok(())
    }

    fn view(&mut self, n: usize) -> &[u8] {
        &self.buf[..n]
    }
}

pub(crate) fn model(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect()
}

pub(crate) fn disk(file: &[u8], refuse: Option<i64>) -> (Disk, Bytes) {
    let bytes: Bytes = Rc::new(RefCell::new(file.to_vec()));
    (Disk { file: bytes.clone(), buf: Vec::new(), refuse }, bytes)
}

fn open(file: &[u8]) -> (Result<Checked<Disk>, Fail>, Bytes) {
    let (d, bytes) = disk(file, None);
    (Checked::open(d, &[(file.len() as u64, sha256(file))], &mut |_, _| {}), bytes)
}

#[test]
fn a_file_reads_back_byte_for_byte_at_any_offset() {
    let file = model(3 * BLOCK as usize + 777);
    let mut d = open(&file).0.expect("the catalogue's file");
    for (offset, want) in
        [(0, 1), (5, 4096), (BLOCK - 3, 9), (BLOCK, BLOCK), (2 * BLOCK + 10, 5 * BLOCK)]
    {
        let mut out = vec![0u8; want as usize];
        let n = d.read(0, offset, &mut out).expect("a checked read");
        assert!(n > 0);
        assert_eq!(&out[..n], &file[offset as usize..offset as usize + n], "at {offset}");
    }
    let mut past = [0u8; 8];
    assert_eq!(d.read(0, file.len() as u64, &mut past), Ok(0), "nothing at the end");
}

#[test]
fn a_file_that_is_not_its_catalogue_s_is_refused_at_open() {
    let file = model(BLOCK as usize + 5);
    let (d, _) = disk(&file, None);
    assert!(matches!(
        Checked::open(d, &[(file.len() as u64, [0u8; 32])], &mut |_, _| {}),
        Err(Fail::Changed)
    ));
}

#[test]
fn a_byte_changed_after_open_fails_its_block_and_no_other() {
    let file = model(3 * BLOCK as usize);
    let (opened, bytes) = open(&file);
    let mut d = opened.expect("the catalogue's file");
    // The disk changes under the reader: one byte of block 1.
    bytes.borrow_mut()[BLOCK as usize + 1234] ^= 0x40;
    let mut out = vec![0u8; 64];
    assert_eq!(d.read(0, BLOCK + 1000, &mut out), Err(Fail::Changed), "the changed block");
    assert_eq!(d.read(0, 5, &mut out), Ok(64), "block 0 is untouched");
    assert_eq!(&out[..], &file[5..69]);
    assert_eq!(d.read(0, 2 * BLOCK, &mut out), Ok(64), "block 2 is untouched");
    let mut across = vec![0u8; 2 * BLOCK as usize];
    assert_eq!(d.read(0, 0, &mut across), Err(Fail::Changed), "a read across it fails whole");
}

#[test]
fn a_refused_fill_is_the_kernel_s_errno() {
    let file = model(BLOCK as usize);
    let (d, _) = disk(&file, Some(-19));
    assert!(matches!(
        Checked::open(d, &[(file.len() as u64, sha256(&file))], &mut |_, _| {}),
        Err(Fail::Refused(-19))
    ));
}
