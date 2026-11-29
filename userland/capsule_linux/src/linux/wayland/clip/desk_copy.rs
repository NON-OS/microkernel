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

//! A guest's clipboard selection to the desktop's, and back out of it. A
//! selection set with focus is read and copied (desk_read.rs). A guest that
//! clears its selection, as a password manager does once a copied password
//! has been pasted, clears the desktop's too, but only while it still holds
//! the text this guest put there, so nothing copied since is lost.

use nonos_app_skeleton::clients::clipboard::{clipboard_clear_if, clipboard_copy, clipboard_generation};

use crate::linux::guest::Guest;

/*
 * The desktop clipboard serves its content only to the app holding focus,
 * and this bridge acts in the background too: it gives way when the desk
 * copied something newer, and takes back its own copy when the guest's
 * source goes. Both go by the clipboard's generation, which says that the
 * entry changed and whether this process made it, never what it holds.
 */
pub fn copy(guest: &mut Guest, source: Option<u32>) {
    super::desk_read::stop(guest);
    match source {
        Some(source) if super::desk::focused(guest) => super::desk_read::start(guest, source),
        Some(_) => {}
        None => clear(guest),
    }
}

/// Just before the keyboard enters: when text was copied on the desktop
/// since this guest copied, the guest's selection gives way (desk_yield.rs).
pub fn yield_to_desk(guest: &mut Guest) {
    if guest.scene.clip.copied.is_none() {
        return;
    }
    let now = clipboard_generation().ok().map(|(now, _)| now);
    if super::desk_yield::desk_newer(guest.scene.clip.copied, now) {
        let (to, clip) = (&mut guest.display.to_client, &mut guest.scene.clip);
        super::desk_yield::give_way(&guest.objects, clip, to);
    }
}

pub(super) fn copied(guest: &mut Guest, text: &[u8]) {
    guest.scene.clip.copied = None;
    if clipboard_copy(text).is_err() {
        return;
    }
    if let Ok((now, true)) = clipboard_generation() {
        guest.scene.clip.copied = Some(now);
    }
}

fn clear(guest: &mut Guest) {
    if let Some(ours) = guest.scene.clip.copied.take() {
        let _ = clipboard_clear_if(ours);
    }
}
