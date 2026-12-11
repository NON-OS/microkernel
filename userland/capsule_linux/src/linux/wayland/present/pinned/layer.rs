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

//! A pinned buffer told to the compositor as the content of the window layer,
//! and the box of it the compositor draws again.

use nonos_app_skeleton::clients::compositor::{layer_content, layer_content_parts, Content};
use nonos_app_skeleton::discover::{lookup_port, lookup_service};

use crate::linux::guest::Guest;

use super::super::super::commit::damage_show::damage::Damage;
use super::super::super::commit::damage_show::damage_boxes::{Boxes, MAX_BOXES};
use super::ground::ground;
use super::held::{count, now, Held};
use super::leave::copied_whole;
use super::plan::Plan;
use super::show::{copied, held, Taken};

// Every box kept apart fits one OP_LAYER_CONTENT_PARTS.
const _: () = assert!(MAX_BOXES <= nonos_app_skeleton::swap::MAX_PARTS);

pub(super) fn show(
    guest: &mut Guest,
    (surface, buffer): (u32, u32),
    p: Plan,
    (said, boxes): (Damage, &Boxes),
) -> Option<Taken> {
    let reader = lookup_service(b"compositor")?.pid;
    let port = lookup_port(b"compositor")?;
    let t = now();
    let peers = (guest.pid, reader, port);
    let handle = super::pins::pin(&mut guest.scene, peers, buffer, p.span, p.own, t)?;
    let seen = u32::try_from(count(handle)).ok()?;
    let was = guest.scene.win.content;
    // A ground that did not go up may have reached the kept client pixels:
    // the window is drawn whole, as the copy draws a window new.
    if was.is_none() && !ground(guest, p) {
        return Some(copied(copied_whole(guest, surface, buffer)));
    }
    let (w, h, _) = p.shape;
    // Said in the pixels of the buffer; told in those of the box, as the copy reads it.
    let said = said.moved(p.cut).on(w, h);
    let changed = changed(said, was.map(|c| c.buffer), buffer, (w, h));
    let Some(changed) = changed else { return Some(held()) };
    let on = guest.scene.win.out?;
    let at = if p.a.framed() { (p.a.cx, p.a.cy) } else { (0, 0) };
    let view = (p.cut.0, p.cut.1, w, h);
    let c = Content { on, handle, at, opaque: p.opaque, changed, view };
    let rid = guest.scene.next_serial();
    // Two boxes or more said apart inside the box: each told alone, so the
    // rows between them are not composed again.
    let apart = match (said, was) {
        (Damage::Rect(x0, y0, x1, y1), Some(_)) => boxes.apart(p.cut, (x0, y0, x1, y1)),
        _ => None,
    };
    let told = match apart.map(|b| b.areas()) {
        Some((parts, n)) => layer_content_parts(port, rid, &c, &parts[..n]),
        None => layer_content(port, rid, &c),
    };
    if told.is_err() {
        // Refused over the ground just drawn: drawn whole instead. A window
        // that showed a pin goes back to its own buffers (present, leave).
        return was.is_none().then(|| copied(copied_whole(guest, surface, buffer)));
    }
    let scene = &mut guest.scene;
    scene.releasing.retain(|r| r.buffer != buffer);
    scene.win.content = Some(Held { buffer, handle, seen, since: t });
    if let Some(prev) = was.filter(|c| c.buffer != buffer) {
        scene.releasing.push(Held { since: t, ..prev });
    }
    Some(held())
}

/// The box of a window `w` x `h` the compositor draws again when the layer
/// that drew `was` draws `buffer`, `said` of it changed; None when nothing
/// did. A layer that drew no buffer until now draws it all. A client
/// other buffer, of the shape of the window (rule.rs same_shape), is a
/// swapchain next: what it said changed is told against what the window
/// showed, as wl_surface.damage is, so that box alone, as a present of the
/// compositor does. A new buffer said nothing of is drawn whole.
pub fn changed(
    said: Damage,
    was: Option<u32>,
    buffer: u32,
    (w, h): (u32, u32),
) -> Option<(u32, u32, u32, u32)> {
    match (said, was) {
        (_, None) => Some((0, 0, w, h)),
        (Damage::None, Some(b)) if b == buffer => None,
        (Damage::Rect(x0, y0, x1, y1), Some(_)) => Some((x0, y0, x1 - x0, y1 - y0)),
        (Damage::None | Damage::Whole, Some(_)) => Some((0, 0, w, h)),
    }
}
