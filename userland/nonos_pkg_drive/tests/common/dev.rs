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

//! A device in memory that counts its reads and caps each at 32 KiB, as the
//! the drive read of kernel does, holding a signed image; and the throwaway
//! anchor that signs it.

use std::cell::{Cell, RefCell};

use nonos_pkg_drive::layout::{CHUNK_BYTES, HEADER_BYTES};
use nonos_pkg_drive::pack::sign::sign;
use nonos_pkg_drive::reader::{Drive, Sectors};
use nonos_pkg_drive::sig::Keys;
use nonos_pkg_drive::Error;

use super::{dir, file, image};

pub struct Mem {
    pub img: RefCell<Vec<u8>>,
    pub reads: Cell<usize>,
}

impl Sectors for &Mem {
    const MAX_BYTES: usize = 32 * 1024;
    fn read(&self, lba: u64, out: &mut [u8]) -> Result<(), Error> {
        assert!(out.len().is_multiple_of(512) && out.len() <= Self::MAX_BYTES, "a read of {}", out.len());
        self.reads.set(self.reads.get() + 1);
        let img = self.img.borrow();
        let at = lba as usize * 512;
        out.copy_from_slice(img.get(at..at + out.len()).ok_or(Error::Range)?);
        Ok(())
    }
}

pub fn fill(mut n: u8) -> impl FnMut(&mut [u8]) -> bool {
    move |o| {
        o.iter_mut().for_each(|b| {
            n = n.wrapping_mul(29).wrapping_add(3);
            *b = n
        });
        true
    }
}

pub struct Anchor(pub nonos_ed25519::KeyPair, pub [u8; nonos_mldsa65::PUBLIC_LEN], pub nonos_mldsa65::SecretKey);

pub fn anchor() -> Anchor {
    let (p, s) = nonos_mldsa65::keypair(&mut fill(5)).unwrap();
    Anchor(nonos_ed25519::KeyPair::from_seed([5; 32]), p, s)
}

pub fn big() -> Vec<u8> {
    (0..5 * CHUNK_BYTES as usize + 321).map(|i| (i * 13 % 247) as u8).collect()
}

pub fn device(a: &Anchor) -> Mem {
    let mut img = image(&[("lib", dir()), ("lib/librustc_driver.so", file(&big())), ("rustc", file(b"rustc"))]);
    assert_eq!(img.len() % 4096, 0, "the image ends on a whole 4096 bytes");
    sign(&mut img[..HEADER_BYTES], &a.0, &a.2, &mut fill(1)).unwrap();
    Mem { img: RefCell::new(img), reads: Cell::new(0) }
}

pub fn open<'m>(m: &'m Mem, a: &Anchor, floor: u64, cache: usize) -> Result<Drive<&'m Mem>, Error> {
    Drive::open(m, m.img.borrow().len() as u64, &Keys { ed25519: &a.0.public, mldsa65: &a.1 }, floor, cache)
}
