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

//! For other crates' tests (feature `testing`, host only): a throwaway
//! anchor made from a seed, a tree packed and signed by it, and a device in
//! memory that caps each read at 32 KiB, as the drive read of the kernel does,
//! and counts its reads. Nothing here is a real key.

use std::cell::{Cell, RefCell};
use std::io::Cursor;

use crate::error::Error;
use crate::header::Role;
use crate::layout::HEADER_BYTES;
use crate::pack::{pack, sign::sign, Item};
use crate::reader::{Drive, Sectors};
use crate::sig::Keys;

/// Deterministic bytes from a seed, as the randomness of ML-DSA-65.
pub fn fill(mut n: u8) -> impl FnMut(&mut [u8]) -> bool {
    move |o| {
        o.iter_mut().for_each(|b| {
            n = n.wrapping_mul(29).wrapping_add(3);
            *b = n
        });
        true
    }
}

/// A throwaway signing anchor, the same for the same seed.
pub struct Anchor {
    pub ed: nonos_ed25519::KeyPair,
    pub ml_pub: [u8; nonos_mldsa65::PUBLIC_LEN],
    pub ml: nonos_mldsa65::SecretKey,
}

impl Anchor {
    pub fn new(seed: u8) -> Anchor {
        let (ml_pub, ml) = nonos_mldsa65::keypair(&mut fill(seed)).expect("a key from the seed");
        Anchor { ed: nonos_ed25519::KeyPair::from_seed([seed; 32]), ml_pub, ml }
    }

    pub fn keys(&self) -> Keys<'_> {
        Keys { ed25519: &self.ed.public, mldsa65: &self.ml_pub }
    }

    /// `items` (sorted by path) packed as an image of `role` and signed.
    pub fn image(&self, items: &[(&str, Item)], role: Role, serial: u64) -> Vec<u8> {
        let mut img = packed(items, role, serial);
        sign(&mut img[..HEADER_BYTES], &self.ed, &self.ml, &mut fill(1)).expect("signed");
        img
    }
}

/// `items` packed, unsigned.
pub fn packed(items: &[(&str, Item)], role: Role, serial: u64) -> Vec<u8> {
    let items: Vec<(Vec<u8>, Item)> = items.iter().map(|(p, i)| (p.as_bytes().to_vec(), i.clone())).collect();
    let mut out = Cursor::new(Vec::new());
    pack(&items, role, "test", serial, &mut out).expect("pack");
    out.into_inner()
}

/// An image as a device: whole sectors, at most 32 KiB a read, counted. The
/// image may be changed under an open drive, to show a reader refuses it.
pub struct Mem {
    pub img: RefCell<Vec<u8>>,
    pub reads: Cell<usize>,
}

impl Mem {
    pub fn new(img: Vec<u8>) -> Mem {
        Mem { img: RefCell::new(img), reads: Cell::new(0) }
    }

    /// The drive on this device, opened against `a` at `floor`.
    pub fn open<'m>(&'m self, a: &Anchor, floor: u64, cache: usize) -> Result<Drive<&'m Mem>, Error> {
        Drive::open(self, self.img.borrow().len() as u64, &a.keys(), floor, cache)
    }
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
