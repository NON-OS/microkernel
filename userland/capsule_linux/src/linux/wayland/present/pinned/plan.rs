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

//! What showing a commit from its pin takes, read off the scene, and
//! whether rule.rs lets the commit be shown so.

use crate::linux::guest::Guest;

use super::super::super::region::opaque_whole;
use super::super::super::reshape::{reshape, Reshape, Shape};
use super::super::frame::fill::window_bytes;
use super::super::frame::geometry::Around;
use super::super::frame::now::around_shape;
use super::super::scaled;
use super::pins::spare;
use super::rule::{paced, pinned, Facts};

/// What showing a commit from its pin takes.
#[derive(Clone, Copy)]
pub(super) struct Plan {
    pub(super) a: Around,
    /// The shape shown: the window geometry box of the buffer, or all of it.
    pub(super) shape: Shape,
    /// The shape of the buffer, which its pin holds whole.
    pub(super) own: Shape,
    /// The corner of the box in the pixels of the buffer: (0, 0) for a buffer shown
    /// whole, else where the window starts inside the shadow its client
    /// draws round it.
    pub(super) cut: (u32, u32),
    /// The bytes of the buffer of the window (frame/fill.rs window_bytes).
    pub(super) bytes: usize,
    pub(super) opaque: bool,
    pub(super) span: (u64, u64),
}

pub(super) fn plan(
    guest: &mut Guest,
    surface: u32,
    buffer: u32,
    (at, run): (u64, u32),
) -> Option<Plan> {
    let (scene, spans) = (&mut guest.scene, &guest.memfd_spans);
    let on =
        scene.win.shown.as_ref().is_some_and(|s| s.surface == surface) && scene.win.out.is_some();
    let layered = !scene.win.base.is_empty() || scene.subs.shown_on(surface);
    let owes = scene.win.owing.is_some() || scene.win.fit.due().is_some() || scene.win.minimized;
    let src = scaled::window(scene, spans, surface, buffer).ok()?;
    let a = around_shape(scene, src.shape);
    let key = (a, scene.win.frame.hover, scene.win.focused);
    let same_shape = reshape(scene.win.shape, src.shape) == Reshape::Same
        && scene.win.origin == src.origin
        && scene.win.bufs.shape() == a.laid(src.shape);
    // At its own size: a window geometry box of it is drawn from the pin
    // as that box (Content view), a scaled one only by the copy.
    let plain = src.raw.is_none();
    let span = super::span::span(scene, spans, buffer);
    let own = scene.buffers.iter().find(|b| b.id == buffer).map(|b| (b.width, b.height, b.stride));
    let f = Facts {
        on,
        layered,
        owes,
        same_shape,
        chrome_current: !a.framed() || scene.win.frame.chrome == Some(key),
        plain,
        pinnable: span.is_some() && own.is_some(),
        paced: paced(
            scene.win.idle_back,
            scene.win.own_last,
            run,
            at,
            spare(scene, &scene.win, buffer),
        ),
    };
    // XRGB, or an opaque region over the whole surface: its alpha unread.
    // The region is held to the surface from its corner, so a box cut from
    // inside it is taken as blended unless the buffer is XRGB.
    let whole = src.cut == (0, 0);
    let opaque = src.opaque || (whole && opaque_whole(scene, surface, (src.shape.0, src.shape.1)));
    let bytes = window_bytes(a, &src);
    let (shape, cut) = (src.shape, src.cut);
    pinned(&f).then_some(Plan { a, shape, own: own?, cut, bytes, opaque, span: span? })
}
