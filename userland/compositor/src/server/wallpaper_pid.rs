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

//! The wallpaper service's pid now, looked up only while the lock screen is
//! up, the one time it decides what is drawn (state/curtain_rule.rs).

use nonos_libc::slice::service::service_lookup_into;

use crate::state::{curtain_rule, Context};

const WALLPAPER: &[u8] = b"wallpaper";

pub fn wallpaper_pid(ctx: &Context) -> Option<u32> {
    if !curtain_rule::up(ctx.scene.layers()) {
        return None;
    }
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(WALLPAPER, Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}
