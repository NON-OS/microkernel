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

//! The walk of MkDriveProof over a drive built here, as the kernel runs it
//! (src/hardware/block_device/data_drive/walk.rs): from the kept header,
//! a file read through the reader a piece at a time into its proof digest.
//! The honest image proves; a flipped chunk on the device is refused; a
//! header signed under another anchor, a dev drive on a release image, is
//! never kept.

mod common;

use common::dev::{anchor, big, device};
use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::proof::{FileProof, PIECE_BYTES};
use nonos_pkg_drive::reader::Drive;
use nonos_pkg_drive::sig::verify_header;
use nonos_pkg_drive::testing::{Anchor, Mem};
use nonos_pkg_drive::Error;

const PATH: &[u8] = b"lib/librustc_driver.so";

fn walk(m: &Mem, block: &[u8]) -> Result<[u8; 32], Error> {
    let cap = m.img.borrow().len() as u64;
    let mut d = Drive::from_kept_header(m, cap, block, 0)?;
    let span = d.file(PATH).ok_or(Error::Range)?;
    let mut proof = FileProof::new(PATH, d.header.serial, span.size);
    let mut piece = vec![0u8; PIECE_BYTES];
    let mut off = 0;
    while off < span.size {
        let want = (span.size - off).min(PIECE_BYTES as u64) as usize;
        let got = d.read_at(span, off, &mut piece[..want])?;
        assert!(got == want && proof.piece(&piece[..want]));
        off += want as u64;
    }
    proof.done().ok_or(Error::Length)
}

fn image(bytes: &[u8], serial: u64) -> [u8; 32] {
    let mut p = FileProof::new(PATH, serial, bytes.len() as u64);
    for piece in bytes.chunks(PIECE_BYTES) {
        assert!(p.piece(piece));
    }
    p.done().unwrap()
}

#[test]
fn the_honest_image_proves_and_another_does_not() {
    let a = anchor();
    let m = device(&a);
    let block = m.img.borrow()[..HEADER_BYTES].to_vec();
    let d = walk(&m, &block).expect("an honest drive walks");
    assert_eq!(d, image(&big(), 1), "the drive's file is the image");
    let mut other = big();
    other[3 * PIECE_BYTES + 9] ^= 0x40;
    assert_ne!(d, image(&other, 1), "a changed image is not the file");
}

#[test]
fn a_flipped_chunk_on_the_drive_is_refused() {
    let a = anchor();
    let m = device(&a);
    let block = m.img.borrow()[..HEADER_BYTES].to_vec();
    let at = {
        let img = m.img.borrow();
        let needle = &big()[2 * PIECE_BYTES..2 * PIECE_BYTES + 64];
        img.windows(64).position(|w| w == needle).expect("the file's third chunk on the device")
    };
    m.img.borrow_mut()[at + 5] ^= 1;
    assert_eq!(walk(&m, &block), Err(Error::Digest));
}

#[test]
fn a_dev_drive_is_not_kept_by_a_release_image() {
    let dev = Anchor::new(5);
    let release = Anchor::new(9);
    let m = device(&dev);
    let block = m.img.borrow()[..HEADER_BYTES].to_vec();
    assert!(verify_header(&block, &dev.keys(), 0).is_ok(), "the dev image keeps it");
    assert_eq!(verify_header(&block, &release.keys(), 0).err(), Some(Error::Signature));
}
