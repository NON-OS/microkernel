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

//! A thought carried between the pair. The image a session leaves an
//! engine as (`Engine::depart` of `tide_engine`) is cut into sealed
//! frames, each a part and the last marked as the last; the other machine
//! gathers them in order and hands the image to its engine. The frames
//! are sealed and counted, so a part changed, dropped, repeated or out of
//! its place ends the carrying, and an image is no longer than `MOST`.

use alloc::vec::Vec;

use crate::link::Seen;
use crate::pair::Pair;
use crate::MeshError;

/// A part of an image, and its last part.
pub const PART: u8 = 0x10;
pub const LAST: u8 = 0x11;

/// The bytes of an image one frame carries.
pub const CHUNK: usize = 16 * 1024;
/// The longest image a machine gathers.
pub const MOST: usize = 64 * 1024 * 1024;

/// The frames that carry `image` to the peer, in the order to send them.
pub fn carry(pair: &mut Pair, image: &[u8]) -> Result<Vec<Vec<u8>>, MeshError> {
    if image.len() > MOST {
        return Err(MeshError::Damaged);
    }
    let mut parts: Vec<&[u8]> = image.chunks(CHUNK).collect();
    let last = parts.pop().unwrap_or(&[]);
    let mut frames = Vec::with_capacity(parts.len() + 1);
    for part in parts {
        frames.push(pair.seal(PART, part)?);
    }
    frames.push(pair.seal(LAST, last)?);
    Ok(frames)
}

/// The parts of an image as they arrive.
#[derive(Default)]
pub struct Gather {
    got: Vec<u8>,
}

impl Gather {
    /// Takes the next frame; the whole image, once its last part is in.
    pub fn take(
        &mut self,
        pair: &mut Pair,
        seen: &Seen,
        frame: &[u8],
    ) -> Result<Option<Vec<u8>>, MeshError> {
        let (kind, body) = pair.open(seen, frame)?;
        if !matches!(kind, PART | LAST) || self.got.len() + body.len() > MOST {
            self.got = Vec::new();
            return Err(MeshError::Damaged);
        }
        self.got.extend_from_slice(&body);
        Ok((kind == LAST).then(|| core::mem::take(&mut self.got)))
    }
}
