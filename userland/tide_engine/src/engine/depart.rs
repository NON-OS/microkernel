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
//! A session moved between two engines of one model, mid-task. `depart`
//! takes the session out of this engine as an image (`moved`) and closes
//! it here, so a moved session runs in one place; `arrive` opens it in
//! another engine, where its context rides the next wave into a fresh
//! cache and its request, if one was running, goes on from the token it
//! had reached. In deterministic mode the tokens after the move are the
//! ones the first engine would have made. The spans a session copies
//! drafts from are grants of its machine and do not move with it.

use super::memo::key;
use super::moved::image;
use super::moved_read::{read, Image};
use super::Engine;
use tide_abi::{errno, Mode};

impl Engine {
    /// The image of session `id`, which is closed here. A session asleep
    /// does not move (`EBUSY`), nor one whose image is longer than `most`
    /// bytes, which stays open (`E2BIG`).
    pub fn depart(&mut self, id: u64, most: usize) -> Result<alloc::vec::Vec<u8>, i32> {
        let model = self.base.model_sha256;
        let prefix = self.session_mut(id)?.spec.prefix;
        let held = match prefix == [0; 32] {
            true => 0,
            false => self.prefix_tokens(&prefix).ok_or(errno::ENOENT)?.len() as u32,
        };
        let s = self.session_mut(id)?;
        if s.asleep {
            return Err(errno::EBUSY);
        }
        let out = image(&model, s, held);
        if out.len() > most {
            return Err(errno::E2BIG);
        }
        self.close_session(id)?;
        Ok(out)
    }

    /// Opens the session `image` holds: its id here and that of its
    /// request, if it has one. Nothing is opened when the image is
    /// refused or the cache has no room for the request.
    pub fn arrive(&mut self, image: &[u8]) -> Result<(u64, Option<u64>), i32> {
        let n_vocab = self.cfg.n_vocab as u32;
        let Image { spec, context, request, .. } = read(&self.base.model_sha256, image)?;
        let sane = |r: &super::Request| {
            let before = r.start_position as usize + r.n_input as usize;
            before + r.produced.len() == context.len()
                && r.delivered <= r.produced.len()
                && r.produced.len() <= r.max_new as usize
                && r.stop.iter().all(|t| *t < n_vocab)
        };
        if context.iter().any(|t| *t >= n_vocab) || request.as_ref().is_some_and(|r| !sane(r)) {
            return Err(errno::EIO);
        }
        let left = request.as_ref().map_or(0, |r| r.max_new as usize - r.produced.len());
        let id = self.open_session(spec)?;
        let slot = self.session_mut(id)?.slot;
        if let Err(e) = self.admit_cache(slot, context.len() + left) {
            self.close_session(id)?;
            return Err(e);
        }
        let (base, wave) = (self.base_for(&spec), self.waves);
        let number = request.is_some().then_some(self.next_request);
        self.next_request += u64::from(number.is_some());
        let s = self.session_mut(id)?;
        s.context = context;
        s.request = request.map(|mut r| {
            r.id = number.unwrap_or_default();
            r.last_wave = wave;
            if base.mode == Mode::Deterministic && r.running() {
                r.memo = Some(key(&base, &r));
            }
            r
        });
        Ok((id, number))
    }
}
