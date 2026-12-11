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

//! depart and arrive: a session taken out of one engine as its image and
//! opened in another engine of the same model (abi/engine.toml
//! [image_v1], [arrive_v1], [arrived_v1]). An image is bytes and a frame
//! carries u32 words, so its bytes go four to a word, little-endian, the
//! last word padded with zero bytes.

use crate::{Body, Reader, WireError, Writer};

/// The words that carry `n_bytes` bytes.
pub fn image_words(n_bytes: u32) -> u32 {
    n_bytes.div_ceil(4)
}

/// Whether `n_words` carry `n_bytes`, an image of at least one byte.
fn carried(n_bytes: u32, n_words: u32) -> Result<(), WireError> {
    match n_bytes > 0 && n_words == image_words(n_bytes) {
        true => Ok(()),
        false => Err(WireError::BadValue),
    }
}

/// The reply of depart, followed by the image in `n_words` words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    pub n_bytes: u32,
    pub n_words: u32,
}

impl Body for Image {
    const SIZE: usize = 8;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.n_bytes)?;
        w.u32(self.n_words)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let i = Image { n_bytes: r.u32()?, n_words: r.u32()? };
        carried(i.n_bytes, i.n_words)?;
        Ok(i)
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_words, 0]
    }
}

/// The call of arrive, followed by the image in `n_words` words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrive {
    pub model: u32,
    pub n_bytes: u32,
    pub n_words: u32,
}

impl Body for Arrive {
    const SIZE: usize = 16;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(self.model)?;
        w.u32(self.n_bytes)?;
        w.u32(self.n_words)?;
        w.u32(0)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let a = Arrive { model: r.u32()?, n_bytes: r.u32()?, n_words: r.u32()? };
        if r.u32()? != 0 || a.model == 0 {
            return Err(WireError::BadValue);
        }
        carried(a.n_bytes, a.n_words)?;
        Ok(a)
    }

    fn tails(&self) -> [u32; 2] {
        [self.n_words, 0]
    }
}

/// The reply of arrive: the session opened, and the request it brought, 0
/// if none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrived {
    pub session: u64,
    pub request: u64,
}

impl Body for Arrived {
    const SIZE: usize = 16;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.session)?;
        w.u64(self.request)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        let a = Arrived { session: r.u64()?, request: r.u64()? };
        if a.session == 0 {
            return Err(WireError::BadValue);
        }
        Ok(a)
    }
}
