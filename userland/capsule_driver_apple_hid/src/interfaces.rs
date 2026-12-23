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

//! The interfaces the records name, each with the keys it holds. A key held
//! goes down once and comes up once, whatever is lost between: when a record
//! is missing, or one cannot be read, nothing says which keys are still
//! down, so every key comes up.

use alloc::collections::BTreeMap;

use crate::count::{one_more, Counts};
use crate::hid_record::{record, KIND_DESCRIPTOR};
use crate::interface::{Fed, Interface};

#[derive(Default)]
pub struct Interfaces {
    open: BTreeMap<u8, Interface>,
    /// The sequence the next record carries, once one was read.
    next: Option<u32>,
    pub counts: Counts,
}

impl Interfaces {
    /// One record as the relay hands it over.
    pub fn take(&mut self, bytes: &[u8]) {
        let Some((kind, iface, seq, bytes)) = record(bytes) else { return self.refuse() };
        self.follow(seq);
        if kind == KIND_DESCRIPTOR {
            self.describe(iface, bytes);
            return;
        }
        let Some(interface) = self.open.get_mut(&iface) else {
            return one_more(&mut self.counts.unknown);
        };
        match interface.feed(bytes) {
            Fed::Taken => {}
            Fed::NotOurs => one_more(&mut self.counts.unknown),
            Fed::Refused => self.refuse(),
        }
    }

    /// The relay closed: MTP is down, and it describes its interfaces again
    /// when it is back.
    pub fn close(&mut self) {
        self.release_all();
        *self = Self::default();
    }

    pub fn tick(&mut self, now_ms: u64) {
        self.open.values_mut().for_each(|i| i.tick(now_ms));
    }

    pub fn release_all(&mut self) {
        self.open.values_mut().for_each(Interface::release_all);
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
        match Interface::new(descriptor) {
            Some(interface) => {
                self.open.insert(iface, interface);
            }
            None => one_more(&mut self.counts.ignored),
        }
    }

    fn refuse(&mut self) {
        one_more(&mut self.counts.refused);
        self.release_all();
    }
}
