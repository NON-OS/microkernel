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
//! Notices the window manager could not deliver yet, kept per receiver in
//! the order they were sent and offered again on later turns. A notice is
//! tried once: a full inbox leaves it here, never in a loop of yields,
//! so a receiver that does not read (a hung program is the usual case)
//! delays nothing the window manager does for anyone else. A receiver with
//! notices waiting takes a new one behind them, so its order holds; a new
//! focus notice takes the place of an older one waiting for the same
//! receiver, as only the latest focus is true. Pure: wm_proofs holds it.

use super::notify::{NOTIFY_KIND_FOCUSED, NOTIFY_LEN};
use super::notify_send::Sent;

/// How many notices wait at once; past it the oldest gives way.
pub const PENDING_MAX: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub to: u32,
    pub frame: [u8; NOTIFY_LEN],
}

impl Notice {
    fn kind(&self) -> u32 {
        u32::from_le_bytes([self.frame[8], self.frame[9], self.frame[10], self.frame[11]])
    }
}

pub struct Pending {
    items: [Option<Notice>; PENDING_MAX],
    len: usize,
    /// Notices that gave way to newer ones with the table full.
    pub given_way: u32,
}

impl Default for Pending {
    fn default() -> Self {
        Self::new()
    }
}

impl Pending {
    pub const fn new() -> Self {
        Self { items: [None; PENDING_MAX], len: 0, given_way: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Notices waiting for `to`.
    pub fn waiting_for(&self, to: u32) -> usize {
        self.iter().filter(|n| n.to == to).count()
    }

    fn iter(&self) -> impl Iterator<Item = &Notice> {
        self.items[..self.len].iter().flatten()
    }

    /// Send `notice` through `send`, tried once at most: true when its
    /// receiver is gone or refuses, and is to be dropped. With notices
    /// already waiting for the receiver it is not tried, and waits behind
    /// them.
    pub fn send(&mut self, notice: Notice, mut send: impl FnMut(&Notice) -> Sent) -> bool {
        if self.waiting_for(notice.to) == 0 {
            match send(&notice) {
                Sent::Done => return false,
                Sent::Gone => return true,
                Sent::Again => {}
            }
        }
        if notice.kind() == NOTIFY_KIND_FOCUSED {
            self.remove(|n| n.to == notice.to && n.kind() == NOTIFY_KIND_FOCUSED);
        }
        self.push(notice);
        false
    }

    /// Offer each waiting notice once more, oldest first, and no notice of
    /// a receiver whose inbox was full this turn: the receivers found gone
    /// are written to `gone`, their notices forgotten, and how many counted.
    pub fn offer_again(
        &mut self,
        mut send: impl FnMut(&Notice) -> Sent,
        gone: &mut [u32],
    ) -> usize {
        let mut full = [0u32; PENDING_MAX];
        let (mut n_full, mut n_gone) = (0usize, 0usize);
        let mut i = 0;
        while i < self.len {
            let Some(notice) = self.items[i] else { break };
            if full[..n_full].contains(&notice.to) {
                i += 1;
                continue;
            }
            match send(&notice) {
                Sent::Done => self.remove_at(i),
                Sent::Again => {
                    full[n_full] = notice.to;
                    n_full += 1;
                    i += 1;
                }
                Sent::Gone => {
                    self.forget(notice.to);
                    if n_gone < gone.len() {
                        gone[n_gone] = notice.to;
                        n_gone += 1;
                    }
                }
            }
        }
        n_gone
    }

    /// Nothing waits for `to` any more.
    pub fn forget(&mut self, to: u32) {
        self.remove(|n| n.to == to);
    }

    fn push(&mut self, notice: Notice) {
        if self.len == PENDING_MAX {
            self.remove_at(0);
            self.given_way = self.given_way.saturating_add(1);
        }
        self.items[self.len] = Some(notice);
        self.len += 1;
    }

    fn remove(&mut self, matches: impl Fn(&Notice) -> bool) {
        let mut i = 0;
        while i < self.len {
            if self.items[i].as_ref().is_some_and(&matches) {
                self.remove_at(i);
            } else {
                i += 1;
            }
        }
    }

    fn remove_at(&mut self, i: usize) {
        self.items.copy_within(i + 1..self.len, i);
        self.len -= 1;
        self.items[self.len] = None;
    }
}
