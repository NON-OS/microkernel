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

//! One exchange with the proxy: bytes taken to send, the frame that
//! carries them, the answer or refusal that comes back, and the answered
//! bytes read out.

use alloc::vec::Vec;

use super::super::frames::{answer, lost, next_seq, numbered, reset, CARRY_MAX, FIRST_SEQ};
use super::{Asked, Broke, Conv, Refusal, UNSENT_MAX};

impl Conv {
    /// Take `bytes` to send. They go in the frames that follow.
    pub fn take(&mut self, bytes: &[u8]) -> Result<(), Refusal> {
        if self.over() {
            return Err(Refusal::Finished);
        }
        if self.unsent.len().saturating_add(bytes.len()) > UNSENT_MAX {
            return Err(Refusal::Full);
        }
        self.unsent.extend_from_slice(bytes);
        Ok(())
    }

    /// The frame the next exchange carries: the asked frame again, else the
    /// next bytes waiting (which become the asked frame), else an empty
    /// poll asking whether anything has arrived.
    pub fn frame(&mut self) -> Vec<u8> {
        if self.asked.is_none() && !self.unsent.is_empty() {
            let n = self.unsent.len().min(CARRY_MAX);
            let bytes: Vec<u8> = self.unsent.drain(..n).collect();
            self.asked = Some(Asked::Bytes { seq: self.seq, bytes });
        }
        match &self.asked {
            Some(Asked::Reset) => reset(self.stream),
            Some(Asked::Bytes { seq, bytes }) => numbered(self.stream, *seq, bytes),
            None => numbered(self.stream, self.seq, &[]),
        }
    }

    /// The proxy answered the last frame with `raw`. False when that is not
    /// an answer at all, which ends the conversation.
    pub fn answered(&mut self, raw: &[u8]) -> bool {
        if self.asked == Some(Asked::Reset) {
            /* Whatever it says, the reset was taken: the proxy answers it
             * only once it has forgotten the conversation. */
            self.asked = None;
            self.seq = FIRST_SEQ;
            return true;
        }
        if lost(raw) {
            self.broke(Broke::Lost);
            return false;
        }
        let Some(a) = answer(raw) else {
            self.broke(Broke::Garbled);
            return false;
        };
        self.asked = None;
        self.pending.extend_from_slice(a.bytes);
        if a.closed {
            /* The far end finished; bytes not yet sent have nowhere to go. */
            self.closed = true;
            self.unsent.clear();
        }
        self.seq = next_seq(self.seq);
        true
    }

    /// A call carrying the last frame was refused outright: the proxy is not
    /// there to ask. What it already answered can still be read.
    pub fn refused(&mut self) {
        self.broke(Broke::Gone);
    }

    /// Nothing more can be asked, for `why`. What was answered can still be
    /// read.
    fn broke(&mut self, why: Broke) {
        self.broken = true;
        self.why = Some(why);
        self.asked = None;
        self.unsent.clear();
    }

    /// Why the proxy can be asked nothing more, if that is not the far end
    /// finishing.
    pub fn why_broken(&self) -> Option<Broke> {
        self.why
    }

    /// Move up to `out.len()` answered bytes into `out`.
    pub fn read(&mut self, out: &mut [u8]) -> usize {
        let n = out.len().min(self.pending.len());
        out[..n].copy_from_slice(&self.pending[..n]);
        self.pending.drain(..n);
        n
    }
}
