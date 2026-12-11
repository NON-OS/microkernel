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
    parts(pair, (PART, LAST), image)
}

/// `bytes` cut into sealed frames of the kind `part`, the last one `last`.
pub(crate) fn parts(
    pair: &mut Pair,
    (part, last): (u8, u8),
    bytes: &[u8],
) -> Result<Vec<Vec<u8>>, MeshError> {
    if bytes.len() > MOST {
        return Err(MeshError::Damaged);
    }
    let mut cut: Vec<&[u8]> = bytes.chunks(CHUNK).collect();
    let end = cut.pop().unwrap_or(&[]);
    let mut frames = Vec::with_capacity(cut.len() + 1);
    for chunk in cut {
        frames.push(pair.seal(part, chunk)?);
    }
    frames.push(pair.seal(last, end)?);
    Ok(frames)
}

/// The parts of an image, or of what else is carried so, as they arrive.
pub struct Gather {
    kinds: (u8, u8),
    got: Vec<u8>,
}

impl Default for Gather {
    fn default() -> Gather {
        Gather::of((PART, LAST))
    }
}

impl Gather {
    pub(crate) fn of(kinds: (u8, u8)) -> Gather {
        Gather { kinds, got: Vec::new() }
    }

    /// Takes the next frame; the whole image, once its last part is in.
    pub fn take(
        &mut self,
        pair: &mut Pair,
        seen: &Seen,
        frame: &[u8],
    ) -> Result<Option<Vec<u8>>, MeshError> {
        let (kind, body) = pair.open(seen, frame)?;
        let ours = kind == self.kinds.0 || kind == self.kinds.1;
        if !ours || self.got.len() + body.len() > MOST {
            self.got = Vec::new();
            return Err(MeshError::Damaged);
        }
        self.got.extend_from_slice(&body);
        Ok((kind == self.kinds.1).then(|| core::mem::take(&mut self.got)))
    }
}
