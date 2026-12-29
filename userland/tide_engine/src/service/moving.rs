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

//! depart and arrive: a session of the caller taken out of its engine as
//! its image, and an image opened as a session of the caller in an engine
//! of the same model (docs/abi/engine.md). The image goes four bytes to a
//! u32 word, little-endian, the last word padded with zero bytes. An image
//! too long for the reply leaves its session where it was. A session
//! asleep moves as it is, its cache taken out of the vault of the host. A
//! session opened on a prefix arrives on it, the prefix run first if this
//! engine does not hold it.

use super::dispatch::{done, only, reply};
use super::requests::global;
use super::table::Named;
use super::{Host, Service};
use alloc::vec::Vec;
use tide_abi::{errno, Arrive, Arrived, Handle, Image, Op, Reader, WireError};

/// The bytes of a frame before the words of an image: the frame and
/// [image_v1].
const HEAD: usize = 16 + 8;

impl Service {
    pub(super) fn depart(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let h: Handle = only(r)?;
        done(r)?;
        let (engine, local) = self.engine_of(h.id, caller)?;
        let most = out.len().saturating_sub(HEAD) / 4 * 4;
        let image = engine.depart_from(local, most, host.vault())?;
        self.sessions.retain(|s| s.id != h.id);
        let words: Vec<u32> = image
            .chunks(4)
            .map(|c| u32::from_le_bytes(core::array::from_fn(|i| c.get(i).copied().unwrap_or(0))))
            .collect();
        let body = Image { n_bytes: image.len() as u32, n_words: words.len() as u32 };
        reply(out, Op::Depart, &body, &[&words])
    }

    pub(super) fn arrive(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let req: Arrive = only(r)?;
        let words = r.tokens(req.n_words).map_err(WireError::errno)?;
        done(r)?;
        let mut image: Vec<u8> = words.iter().flat_map(u32::to_le_bytes).collect();
        if image[req.n_bytes as usize..].iter().any(|b| *b != 0) {
            return Err(errno::EINVAL);
        }
        image.truncate(req.n_bytes as usize);
        self.model_of(req.model, caller)?;
        let (runner, _) = host.runners(req.model, 0);
        let engine = &mut self.model_of(req.model, caller)?.engine;
        let (local, request) = match runner {
            Some(runner) => engine.arrive_on(runner, &image)?,
            None => engine.arrive(&image)?,
        };
        let session = self.session_id();
        self.sessions.push(Named { id: session, owner: caller, model: req.model, local });
        let request = request.map_or(0, |n| global(req.model, n));
        reply(out, Op::Arrive, &Arrived { session, request }, &[])
    }
}
