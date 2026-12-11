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

//! A drive built from the header block the kernel verified, as the vfs
//! builds it: sector 0 is never read again, so a change there after the
//! kernel kept the drive changes nothing; the roots in the block must still
//! match the group list and table on the device.

mod common;

use common::dev::{anchor, device};
use nonos_pkg_drive::reader::Drive;
use nonos_pkg_drive::Error;

#[test]
fn a_kept_header_is_used_and_sector_0_is_never_read_again() {
    let a = anchor();
    let m = device(&a);
    let block = m.img.borrow()[..nonos_pkg_drive::layout::HEADER_BYTES].to_vec();
    m.img.borrow_mut()[0] ^= 0xFF;
    let cap = m.img.borrow().len() as u64;
    let mut d = Drive::from_kept_header(&m, cap, &block, 1 << 20).unwrap();
    let f = d.file(b"rustc").unwrap();
    let mut r = [0; 5];
    assert_eq!(d.read_at(f, 0, &mut r).unwrap(), 5);
    assert_eq!(&r, b"rustc");
    let mut other = block.clone();
    other[120] ^= 1;
    assert_eq!(Drive::from_kept_header(&m, cap, &other, 0).err(), Some(Error::Digest), "roots it does not match");
    assert_eq!(Drive::from_kept_header(&m, 4096, &block, 0).err(), Some(Error::Geometry), "a drive too small");
}
