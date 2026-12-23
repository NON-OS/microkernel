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

//! The wallpapers the Appearance step has read so far. One is read when the
//! keys rest on it, then the ones beside it, so the next key finds its
//! picture there; a few are held at a time.

use alloc::vec::Vec;

use nonos_policy_proto::wallpaper_labels::WALLPAPER_LABELS;

const HELD: usize = 4;

#[derive(Default)]
pub struct Previews {
    /// Each with its catalog index, and no pixels when the store of this
    /// boot could not give it.
    held: Vec<(u8, Option<Vec<u32>>)>,
}

impl Previews {
    /// What wallpaper `index` looks like: `None` until it was asked for,
    /// and `Some(None)` when there is no picture of it.
    pub fn get(&self, index: u8) -> Option<Option<&[u32]>> {
        self.held.iter().find(|h| h.0 == index).map(|h| h.1.as_deref())
    }

    /// The wallpaper to read next while `sel` is highlighted.
    pub fn wanted(&self, sel: u8) -> Option<u8> {
        [Some(sel), sel.checked_add(1), sel.checked_sub(1)]
            .into_iter()
            .flatten()
            .filter(|&i| usize::from(i) < WALLPAPER_LABELS.len())
            .find(|&i| self.get(i).is_none())
    }

    /// Hold `picture` of `index`, in place of the one furthest from `sel`.
    pub fn hold(&mut self, index: u8, picture: Option<Vec<u32>>, sel: u8) {
        self.make_room(sel);
        self.held.push((index, picture));
    }

    /// Let one go before the next is read, so memory never holds one more.
    pub fn make_room(&mut self, sel: u8) {
        if self.held.len() < HELD {
            return;
        }
        let far = (0..self.held.len()).max_by_key(|&i| self.held[i].0.abs_diff(sel));
        if let Some(i) = far {
            self.held.swap_remove(i);
        }
    }

    /// Read the next one wanted through `read`; true when it is the one
    /// highlighted. None is before the store has `settled`: until then it
    /// has none of them, and that is no answer to hold.
    pub fn read_next(
        &mut self,
        sel: u8,
        settled: impl FnOnce() -> bool,
        read: impl FnOnce(usize) -> Option<Vec<u32>>,
    ) -> bool {
        let Some(index) = self.wanted(sel).filter(|_| settled()) else { return false };
        self.make_room(sel);
        self.hold(index, read(usize::from(index)), sel);
        index == sel
    }
}
