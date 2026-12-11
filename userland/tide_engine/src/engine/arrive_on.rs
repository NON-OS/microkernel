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

//! A session that arrives on a prefix the engine does not hold at its
//! width: the prefix is run here first from the tokens the image carries,
//! so the session opens on it as it was opened where it departed, and its
//! receipt names the same prefix.

use super::moved_read::{read, Image};
use super::{Engine, Runner};
use tide_abi::errno;

impl Engine {
    /// As `arrive`, running with `runner` the prefix of the image when the
    /// engine does not hold it at the width of the session.
    pub fn arrive_on(
        &mut self,
        runner: &mut dyn Runner,
        image: &[u8],
    ) -> Result<(u64, Option<u64>), i32> {
        match self.arrive(image) {
            Err(e) if e == errno::ENOENT || e == errno::EINVAL => {
                let Image { spec, held, context, .. } = read(&self.base.model_sha256, image)?;
                if held == 0 {
                    return Err(e);
                }
                self.put_prefix(runner, &context[..held], spec.kv_bits)?;
                self.arrive(image)
            }
            done => done,
        }
    }
}
