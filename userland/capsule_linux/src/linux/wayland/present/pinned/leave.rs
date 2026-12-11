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

//! A window back on its own buffers, drawn whole by the copy path, and the
//! buffer its layer drew given back or given up.

use nonos_app_skeleton::clients::compositor::{layer_content, Content};
use nonos_app_skeleton::discover::lookup_port;

use crate::linux::guest::Guest;

use super::super::draw::Drew;
use super::held::{now, Held};
use super::show::give_back;

/// `buffer` drawn whole into the buffers of the window by the copy path.
pub(super) fn copied_whole(guest: &mut Guest, surface: u32, buffer: u32) -> Drew {
    guest.scene.win.frame.chrome = None;
    super::super::show::present(guest, surface, buffer)
}

/// Back to the buffers of the window: `buffer` drawn whole into them by the
/// copy path, then the layer told to draw no content. The buffer the layer
/// drew is given back once the compositor lets it go; one the compositor
/// still draws (the clear refused) stays the window until a later commit
/// clears it.
pub(super) fn leave(guest: &mut Guest, surface: u32, buffer: u32) -> Drew {
    let drew = copied_whole(guest, surface, buffer);
    let (Some(port), Some(on), Some(held)) =
        (lookup_port(b"compositor"), guest.scene.win.out, guest.scene.win.content)
    else {
        return drew;
    };
    let (w, h) =
        (guest.scene.win.shape.map_or(0, |s| s.0), guest.scene.win.shape.map_or(0, |s| s.1));
    let (changed, view) = ((0, 0, w, h), (0, 0, 0, 0));
    let c = Content { on, handle: 0, at: (0, 0), opaque: false, changed, view };
    let rid = guest.scene.next_serial();
    if drew == Drew::Shown && layer_content(port, rid, &c).is_ok() {
        guest.scene.win.content = None;
        guest.scene.releasing.push(Held { since: now(), ..held });
    }
    drew
}

/// The client destroyed `buffer`: a window its layer draws it on is drawn
/// into its own buffers from it first, while it is there to read, and its
/// pin is given up. It is given back to nobody: it is gone.
pub fn buffer_gone(guest: &mut Guest, buffer: u32) {
    let scene = &guest.scene;
    let windows = core::iter::once(&scene.win).chain(scene.behind.iter());
    let on = |w: &&super::super::super::scene_window::Window| {
        w.content.is_some_and(|h| h.buffer == buffer)
    };
    if let Some(id) = windows.filter(on).find_map(|w| w.window) {
        if super::super::super::window_front::select_window(guest, id) {
            let _ = give_back(guest);
        }
    }
    guest.scene.releasing.retain(|h| h.buffer != buffer);
    super::pins::unpin(&mut guest.scene, guest.pid, buffer);
}
