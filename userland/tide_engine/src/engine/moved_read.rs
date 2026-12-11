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
//! Agents as processes: a session not riding the waves can sleep, its cache
//! Reads the image of a moved session (`moved`): every count checked
//! against the bytes that are there, every code against the ABI, and the
//! closing digest before anything is taken from it.

use super::moved::MAGIC;
use super::{Request, SessionSpec};
use crate::sample::Sampling;
use alloc::vec::Vec;
use nonos_hash::sha256;
use tide_abi::{errno, prefix_id, EndState, KvBits, Mode, Priority};

/// What an image holds.
pub(super) struct Image {
    pub spec: SessionSpec,
    /// The tokens of the context that are the prefix of the spec.
    pub held: usize,
    pub context: Vec<u32>,
    pub request: Option<Request>,
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], i32> {
        let (head, rest) = self.0.split_at_checked(N).ok_or(errno::EIO)?;
        self.0 = rest;
        head.try_into().map_err(|_| errno::EIO)
    }

    fn word(&mut self) -> Result<u32, i32> {
        self.take().map(u32::from_le_bytes)
    }

    fn tokens(&mut self) -> Result<Vec<u32>, i32> {
        let n = self.word()? as usize;
        if n > self.0.len() / 4 {
            return Err(errno::EIO);
        }
        (0..n).map(|_| self.word()).collect()
    }
}

/// What an image holds: the spec, the context, the tokens of it that are
/// the prefix the spec names, and the request with no id yet. `EIO` for
/// an image that is cut, changed or not one; `EINVAL` for one of another
/// model than `model`.
pub(super) fn read(model: &[u8; 32], bytes: &[u8]) -> Result<Image, i32> {
    let (body, sum) = bytes.split_at_checked(bytes.len().saturating_sub(32)).ok_or(errno::EIO)?;
    if sum != sha256(body).as_slice() || !body.starts_with(MAGIC) {
        return Err(errno::EIO);
    }
    let mut r = Reader(&body[MAGIC.len()..]);
    if r.take::<32>()? != *model {
        return Err(errno::EINVAL);
    }
    let bad = |_| errno::EIO;
    let spec = SessionSpec {
        priority: Priority::from_u32(r.word()?).map_err(bad)?,
        mode: Mode::from_u32(r.word()?).map_err(bad)?,
        kv_bits: KvBits::from_u32(r.word()?).map_err(bad)?,
        draft_k: r.word()?,
        seed: r.take().map(u64::from_le_bytes)?,
        prefix: [0; 32],
    };
    let held = r.word()? as usize;
    let context = r.tokens()?;
    let spec = match held {
        0 => spec,
        n if n <= context.len() => {
            SessionSpec { prefix: prefix_id(model, context[..n].iter().copied()), ..spec }
        }
        _ => return Err(errno::EIO),
    };
    let request = match r.word()? {
        0 => None,
        1 => Some(request(&mut r, spec.seed)?),
        _ => return Err(errno::EIO),
    };
    if !r.0.is_empty() {
        return Err(errno::EIO);
    }
    Ok(Image { spec, held, context, request })
}

fn request(r: &mut Reader, seed: u64) -> Result<Request, i32> {
    let max_new = r.word()?;
    let sampling =
        Sampling { seed, temperature_16: r.word()?, top_k: r.word()?, top_p_16: r.word()? };
    let state = EndState::from_u32(r.word()?).map_err(|_| errno::EIO)?;
    let (n_input, delivered) = (r.word()?, r.word()? as usize);
    let start_position = r.take().map(u64::from_le_bytes)?;
    let input_sha256 = r.take()?;
    let (stop, produced) = (r.tokens()?, r.tokens()?);
    Ok(Request {
        id: 0,
        max_new,
        stop,
        sampling,
        produced,
        delivered,
        state,
        start_position,
        n_input,
        input_sha256,
        last_wave: 0,
        memo: None,
    })
}
