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

//! tokenize and detokenize: text turned into the tokens of an open model and
//! back, with the vocabulary the host read from its file, so an agent needs
//! none of the files of the model. A host that reads no vocabulary answers
//! ENOSYS (Host::tokenize); a handle that names no open model, ENOENT.

use alloc::vec;
use alloc::vec::Vec;

use super::dispatch::{done, only, reply};
use super::{Host, Service};
use tide_abi::{
    errno, pack_text, text_words, unpack_text, Ids, Op, Reader, Text, TextTokens, WireError,
};

/// The most text one call carries, and the most tokens one detokenize takes.
pub const TEXT_BYTES_MAX: u32 = 256 * 1024;
pub const IDS_MAX: u32 = 64 * 1024;

impl Service {
    pub(super) fn tokenize(
        &mut self,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let t: Text = only(r)?;
        if t.n_bytes > TEXT_BYTES_MAX {
            return Err(errno::E2BIG);
        }
        let words: Vec<u32> =
            r.tokens(text_words(t.n_bytes)).map_err(WireError::errno)?.iter().collect();
        done(r)?;
        self.open(t.model)?;
        let mut bytes = vec![0u8; t.n_bytes as usize];
        unpack_text(&words, t.n_bytes, &mut bytes).map_err(WireError::errno)?;
        let text = core::str::from_utf8(&bytes).map_err(|_| errno::EINVAL)?;
        let (ids, stop) = host.tokenize(t.model, text, t.chat == 1)?;
        let body = TextTokens { n_tokens: ids.len() as u32, n_stop: stop.len() as u32 };
        reply(out, Op::Tokenize, &body, &[&ids, &stop])
    }

    pub(super) fn detokenize(
        &mut self,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let q: Ids = only(r)?;
        if q.n_tokens > IDS_MAX {
            return Err(errno::E2BIG);
        }
        let ids: Vec<u32> = r.tokens(q.n_tokens).map_err(WireError::errno)?.iter().collect();
        done(r)?;
        self.open(q.model)?;
        let bytes = host.detokenize(q.model, &ids)?;
        let n = u32::try_from(bytes.len()).map_err(|_| errno::E2BIG)?;
        let mut words = vec![0u32; text_words(n) as usize];
        pack_text(&bytes, &mut words).map_err(WireError::errno)?;
        reply(out, Op::Detokenize, &Text { model: q.model, chat: 0, n_bytes: n }, &[&words])
    }

    fn open(&self, model: u32) -> Result<(), i32> {
        match self.models.iter().any(|m| m.handle == model) {
            true => Ok(()),
            false => Err(errno::ENOENT),
        }
    }
}
