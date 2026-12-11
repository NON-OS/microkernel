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

//! The server half of pacing (docs/nsh/nsh-v1-wire-pace.md). The server
//! answers every `INPUT`, `WINDOW`, `SIGNAL` and `KEEPALIVE` with exactly
//! one frame: the shell output held since the last answer, or a
//! `KEEPALIVE`. While the client has sent such a frame in the last
//! `LINGER_MS`, small output (the echo of a keystroke) is held for the
//! next answer instead of sent when it comes, so the frames the server
//! sends follow the cadence of the client and not of the keys. Output
//! larger than the smallest bucket goes at once. Held output goes at the
//! first tick once the client has sent nothing for `SILENT_MS`, and always
//! before `EXIT`.

use super::Server;
use crate::Why;
use alloc::vec::Vec;
use nsh_wire::pad::SMALL_BODY;
use nsh_wire::{Expect, Kind};

pub(crate) const LINGER_MS: u64 = 3_000;
pub(crate) const SILENT_MS: u64 = 100;

#[derive(Default)]
pub(crate) struct Held {
    pub output: Vec<u8>,
    pub last_client_ms: Option<u64>,
}

impl<A, S, R> Server<A, S, R> {
    /// A frame the client paces arrived at `now_ms`: answer it.
    pub(super) fn answer_paced(&mut self, now_ms: u64) -> Result<(), Why> {
        let Some(l) = self.live.as_mut() else { return Ok(()) };
        l.held.last_client_ms = Some(now_ms);
        let out = core::mem::take(&mut l.held.output);
        match out.is_empty() {
            true => self.send(Kind::Keepalive, &[], Expect::ClientSession),
            false => self.send(Kind::Output, &out, Expect::ClientSession),
        }
    }

    /// Whether `bytes` of output join the held output for the next answer.
    pub(super) fn hold(&mut self, bytes: &[u8], now_ms: u64) -> bool {
        let Some(l) = self.live.as_mut() else { return false };
        let recent = l.held.last_client_ms.is_some_and(|t| now_ms.saturating_sub(t) < LINGER_MS);
        if !recent || l.held.output.len() + bytes.len() > SMALL_BODY {
            return false;
        }
        l.held.output.extend_from_slice(bytes);
        true
    }

    /// The held output, taken to go out now ahead of anything else.
    pub(super) fn take_held(&mut self) -> Vec<u8> {
        self.live.as_mut().map(|l| core::mem::take(&mut l.held.output)).unwrap_or_default()
    }

    /// Send held output once the client has gone quiet.
    pub(super) fn flush_quiet(&mut self, now_ms: u64) -> Result<(), Why> {
        let Some(l) = self.live.as_ref() else { return Ok(()) };
        let quiet = l.held.last_client_ms.is_none_or(|t| now_ms.saturating_sub(t) >= SILENT_MS);
        if quiet && !l.held.output.is_empty() {
            let out = self.take_held();
            return self.send(Kind::Output, &out, Expect::ClientSession);
        }
        Ok(())
    }
}
