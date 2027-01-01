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

//! The interfaces the records name: the trackpad, and the others each with
//! the keys it holds. A key held goes down once and comes up once, whatever is
//! lost between: when a record is missing, or one cannot be read, nothing says
//! which keys are still down, so every key comes up, and so does the click of
//! the trackpad. A bad report of the trackpad itself touches no key.

use alloc::collections::BTreeMap;

use crate::count::{one_more, Counts, Posts};
use crate::hid_record::{record, KIND_DESCRIPTOR, KIND_FEATURE};
use crate::interface::Fed;
use crate::keyboard::Keyboard;
use crate::trackpad::Trackpad;
use crate::typing::Typing;

#[derive(Default)]
pub struct Interfaces {
    open: BTreeMap<u8, Keyboard>,
    trackpad: Trackpad,
    /// The sequence the next record carries, once one was read.
    next: Option<u32>,
    typing: Typing,
    pub counts: Counts,
    pub posts: Posts,
}

impl Interfaces {
    /// One record as the relay hands it over.
    pub fn take(&mut self, bytes: &[u8]) {
        let Some((kind, iface, seq, bytes)) = record(bytes) else { return self.refuse() };
        self.follow(seq);
        match kind {
            KIND_DESCRIPTOR => return self.describe(iface, bytes),
            KIND_FEATURE => return self.surface(iface, bytes),
            _ => {}
        }
        match self.trackpad.feed(iface, bytes, self.typing.fresh(), &mut self.posts) {
            None => {}
            Some(Fed::Taken) => return,
            Some(Fed::NotOurs) => return one_more(&mut self.counts.unknown),
            Some(Fed::Refused) => return one_more(&mut self.counts.refused),
        }
        let Some(interface) = self.open.get_mut(&iface) else {
            return one_more(&mut self.counts.unknown);
        };
        match interface.feed(bytes) {
            Fed::Taken if interface.typed => self.typing.typed(),
            Fed::Taken => {}
            Fed::NotOurs => one_more(&mut self.counts.unknown),
            Fed::Refused => self.refuse(),
        }
    }

    /// The relay closed: MTP is down, and it describes its interfaces again
    /// when it is back.
    pub fn close(&mut self) {
        self.release_all();
        *self = Self { posts: core::mem::take(&mut self.posts), ..Self::default() };
    }

    pub fn tick(&mut self, now_ms: u64) {
        self.typing.tick(now_ms);
        self.open.values_mut().for_each(|i| i.tick(now_ms));
        self.trackpad.tick(now_ms, &mut self.posts);
    }

    pub fn release_all(&mut self) {
        self.open.values_mut().for_each(Keyboard::release_all);
        self.trackpad.release(&mut self.posts);
    }

    /// Hold the record to the sequence. One that goes back is of a relay
    /// opened since, by an MTP that describes its interfaces anew.
    fn follow(&mut self, seq: u32) {
        match self.next.map(|next| seq.wrapping_sub(next) as i32) {
            None | Some(0) => {}
            Some(1..) => {
                one_more(&mut self.counts.gaps);
                self.release_all();
            }
            Some(_) => self.close(),
        }
        self.next = Some(seq.wrapping_add(1));
    }

    fn describe(&mut self, iface: u8, descriptor: &[u8]) {
        if let Some(mut before) = self.open.remove(&iface) {
            before.release_all();
        }
        let pointer = self.trackpad.describe(iface, descriptor, &mut self.posts);
        match Keyboard::new(descriptor) {
            Some(interface) => {
                self.open.insert(iface, interface);
            }
            None if pointer => {}
            None => one_more(&mut self.counts.ignored),
        }
    }

    /// The kernel asks the trackpad alone for a feature report, so the
    /// interface that answered is the trackpad.
    fn surface(&mut self, iface: u8, answer: &[u8]) {
        self.trackpad.surface(iface, answer, &mut self.posts);
        if let Some(mut keys) = self.open.remove(&iface) {
            keys.release_all();
        }
    }

    fn refuse(&mut self) {
        one_more(&mut self.counts.refused);
        self.release_all();
    }
}
