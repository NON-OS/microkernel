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

//! A buffer handed to the plane (direct.rs picks it): the band composed
//! onto the primary where it lies, SCANOUT sent, and what the driver's
//! answer means. Taken, the plane shows the buffer and the damage is spent;
//! refused, the driver, the buffer or this frame is set aside by its errno.

use core::sync::atomic::{fence, Ordering};

use nonos_gfx_wire::body::surface::ARGB8888;
use nonos_gfx_wire::errno::ESTALE;
use nonos_gfx_wire::{Rect, Scanout};

use super::indicator_band::band;
use super::to_screen::to_screen;
use crate::display::WireLink;
use crate::state::direct_rule::{refusal, Refusal};
use crate::state::Context;
use crate::sw_blitter::Surface;

pub(super) fn scan(
    ctx: &mut Context,
    link: &WireLink,
    (handle, s): (u64, Surface),
) -> Result<(), ()> {
    // The band's pixels, current on the primary, for the driver's plane.
    let b = band(ctx.width, ctx.height);
    let since = ctx.trace.mark();
    let _ = to_screen(ctx, b);
    ctx.trace.composed(since, b);
    fence(Ordering::Release);
    let req = Scanout {
        handle,
        serial: link.serial,
        width: s.width,
        height: s.height,
        stride: s.stride,
        format: ARGB8888,
        band: Rect { x: b.x, y: b.y, width: b.width, height: b.height },
    };
    let since = ctx.trace.mark();
    let answer = crate::display::ops::scanout(ctx.gfx_port, 0, &req);
    ctx.trace.flipped(since);
    match answer {
        Ok(()) => {
            ctx.direct.plane = Some(handle);
            while ctx.damage.drain().is_some() {}
            ctx.trace.scanned(handle);
            Ok(())
        }
        Err(e) => {
            match refusal(e) {
                Refusal::Driver => ctx.direct.refuse_driver(),
                Refusal::Buffer => ctx.direct.refuse(handle),
                Refusal::Frame if e == ESTALE => {
                    if let Some(w) = ctx.wire.as_mut() {
                        w.stale = true;
                    }
                }
                Refusal::Frame => {}
            }
            Err(())
        }
    }
}
