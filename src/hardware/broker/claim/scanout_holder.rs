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
//! Whether a process holds the screen: a claim made ready on a device whose
//! claim took the scanout of the boot framebuffer. Its pictures are what the
//! person sees, so only it is handed the consent band to show.

use super::state::claims;
use super::types::Stage;
use crate::hardware::broker::bootfb;

pub(crate) fn holds_scanout(pid: u32) -> bool {
    let covering = |c: &&super::types::Claim| bootfb::covers(c.device_id);
    claims().iter().filter(covering).any(|c| c.pid == pid && c.stage == Stage::Ready)
}
