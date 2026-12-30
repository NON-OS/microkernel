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

//! A session taken out of its engine as its image (`moved`), and closed
//! there. A session asleep keeps its context in memory as it sleeps, so
//! its image is made without waking it, and the cache it left in the vault
//! is taken away: an image of a session asleep is one of a session awake.

use super::moved::image;
use super::{Engine, Vault};
use alloc::vec::Vec;
use tide_abi::errno;

impl Engine {
    /// The image of session `id`, which is closed here. A session asleep
    /// does not move (`EBUSY`), nor one whose image is longer than `most`
    /// bytes, which stays open (`E2BIG`).
    pub fn depart(&mut self, id: u64, most: usize) -> Result<Vec<u8>, i32> {
        self.leave(id, most, None)
    }

    /// As `depart`, and a session asleep moves too: its context is in
    /// memory as it slept, so its image is made without waking it, and
    /// the cache it left in `vault` is taken away. An image of a session
    /// asleep is no different from one of a session awake.
    pub fn depart_from(
        &mut self,
        id: u64,
        most: usize,
        vault: &mut dyn Vault,
    ) -> Result<Vec<u8>, i32> {
        self.leave(id, most, Some(vault))
    }

    fn leave(
        &mut self,
        id: u64,
        most: usize,
        vault: Option<&mut dyn Vault>,
    ) -> Result<Vec<u8>, i32> {
        let model = self.base.model_sha256;
        let prefix = self.session_mut(id)?.spec.prefix;
        let held = match prefix == [0; 32] {
            true => 0,
            false => self.prefix_tokens(&prefix).ok_or(errno::ENOENT)?.len() as u32,
        };
        let s = self.session_mut(id)?;
        let asleep = s.asleep;
        if asleep && vault.is_none() {
            return Err(errno::EBUSY);
        }
        let out = image(&model, s, held);
        if out.len() > most {
            return Err(errno::E2BIG);
        }
        if let (true, Some(vault)) = (asleep, vault) {
            vault.remove(id).map_err(|_| errno::EIO)?;
        }
        self.close_session(id)?;
        Ok(out)
    }
}
