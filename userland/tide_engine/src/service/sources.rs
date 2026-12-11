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
//! put_source: a span of a granted file, as tokens, for the session
//! copy drafts (`engine::copy`). The session is that of its opener; the reply
//! echoes its handle.

use super::dispatch::{done, only, reply};
use super::Service;
use alloc::vec::Vec;
use tide_abi::{Handle, Op, PutSource, Reader, WireError};

impl Service {
    pub(super) fn put_source(
        &mut self,
        caller: u32,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let req: PutSource = only(r)?;
        let span: Vec<u32> = r.tokens(req.n_tokens).map_err(WireError::errno)?.iter().collect();
        done(r)?;
        let (engine, local) = self.engine_of(req.session, caller)?;
        engine.put_source(local, &span)?;
        reply(out, Op::PutSource, &Handle { id: req.session }, &[])
    }
}
