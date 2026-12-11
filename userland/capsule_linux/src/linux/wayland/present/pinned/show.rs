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

//! A commit shown from its pinned buffer, and the way of the window back to its
//! own buffers. Shown so, the buffer of the window holds its frame and the
//! frame ground where the pixels of the client go, and the compositor draws
//! the client buffer over that (OP_LAYER_CONTENT): what the copy path
//! made by flattening those pixels over the same ground (frame/fill.rs).

use crate::linux::guest::Guest;

use super::super::super::commit::damage_show::damage::Damage;
use super::super::super::commit::damage_show::damage_boxes::Boxes;
use super::super::draw::Drew;
use super::held::now;
use super::layer::show;
use super::leave::leave;
use super::plan::plan;
use super::rule::run;

pub use super::leave::buffer_gone;

/// How a commit this path took was shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Taken {
    pub drew: Drew,
    /// Drawn whole into the buffers of the window by the copy path, so the
    /// buffer was read out of the guest whole.
    pub copied: bool,
}

/// `buffer` committed on the window `surface`, `said` of it changed. Shown
/// from its pin when rule.rs allows and the kernel pins it: Drew::Held, and
/// the window keeps the buffer until the compositor lets it go (held.rs).
/// A window that showed a pin until now and cannot show this one so is
/// drawn whole into its own buffers first. None: the copy path shows it.
pub fn present(
    guest: &mut Guest,
    surface: u32,
    buffer: u32,
    said: Damage,
    boxes: &Boxes,
) -> Option<Taken> {
    let win = &mut guest.scene.win;
    if win.committed != Some(buffer) {
        win.turn = win.committed.replace(buffer);
    }
    let at = now();
    let win = &guest.scene.win;
    let run = run(win.run, win.own_last.or(win.idle_back), at);
    let taken = match plan(guest, surface, buffer, (at, run))
        .and_then(|p| show(guest, (surface, buffer), p, (said, boxes)))
    {
        Some(taken) => Some(taken),
        None => guest.scene.win.content.is_some().then(|| copied(leave(guest, surface, buffer))),
    };
    let win = &mut guest.scene.win;
    let own = win.content.is_none().then_some(at);
    win.idle_back = win.idle_back.and(own);
    win.own_last = own;
    win.run = if own.is_some() { run } else { 0 };
    taken
}

/// The window that showed one buffer for rule.rs IDLE_MS, or whose
/// subsurfaces changed, draws it into its own buffers and gives it back.
pub fn give_back(guest: &mut Guest) -> Drew {
    let (Some(h), Some(shown)) = (guest.scene.win.content, guest.scene.win.shown) else {
        return Drew::Nothing;
    };
    leave(guest, shown.surface, h.buffer)
}

pub(super) fn held() -> Taken {
    Taken { drew: Drew::Held, copied: false }
}

pub(super) fn copied(drew: Drew) -> Taken {
    Taken { drew, copied: true }
}
