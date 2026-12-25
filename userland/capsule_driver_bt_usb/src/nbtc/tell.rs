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

//! What the link tells the board, through the capsule's `Env`.

use super::board::Board;
use super::ops::{IDLE, SCANNING};
use super::part::{Identity, Level, Part, LEVELS_MAX};
use crate::link::Answer;
use nonos_bt_hogp::host::Battery;

impl<K> Board<K> {
    /// HID is ready on the link: pairing asks nothing more of the user.
    pub fn ready(&mut self, keyboard: bool, mouse: bool, keys_post: bool) {
        (self.ready, self.part, self.answer) =
            (Some((keyboard, mouse, keys_post)), Part::None, None);
    }

    /// The link runs on this bond. A bond pairing just made uses up the
    /// pairing window: one start lets one device in.
    pub fn linked(&mut self, who: Identity, fresh: bool) {
        self.current = Some(who);
        self.keep_name(who);
        if fresh {
            (self.pair_until, self.failed) = (0, None);
        }
    }

    /// The link is over: nothing of it is left to report.
    pub fn ended(&mut self) {
        (self.ready, self.current, self.part, self.answer) = (None, None, Part::None, None);
        self.drop_link = false;
        self.state = if self.scan { SCANNING } else { IDLE };
        self.levels.retain(|l| l.who.is_some());
    }

    /// A level for the bond the link runs on. A level for a Battery Service
    /// already kept replaces it.
    pub fn battery(&mut self, b: Battery) {
        let who = self.current;
        let same = |l: &Level| l.who == who && l.instance == b.instance;
        match self.levels.iter().position(same) {
            Some(i) => self.levels[i].percent = b.percent,
            None if self.levels.len() < LEVELS_MAX => {
                self.levels.push(Level { who, instance: b.instance, percent: b.percent })
            }
            None => {}
        }
    }

    /// A pairing failed: kept for Settings to say why, past the link's end.
    pub fn pairing_failed(&mut self, failed: nonos_bt_proto::Failed) {
        self.failed = Some(failed);
    }

    /// The controller took the link down (`reason`, Vol 1, Part F, 2). One
    /// lost while a window is open and before HID was ready was a pairing
    /// that did not finish, most often a device gone out of range or off:
    /// kept for Settings to say, unless SMP already said why it failed.
    pub fn lost(&mut self, reason: u8, now_ms: u64) {
        let pairing = self.ready.is_none() && self.may_pair(now_ms) && reason != 0;
        if pairing && self.failed.is_none() {
            let lost = nonos_bt_proto::Failed { reason, by_peer: false, lost: true };
            self.failed = Some(lost);
        }
        self.ended();
    }

    pub fn ask(&mut self, part: Part) {
        (self.part, self.answer) = (part, None);
    }

    /// The user's answer, once: the link acts on it only once.
    pub fn take_answer(&mut self) -> Option<Answer> {
        self.answer.take()
    }

    pub fn may_pair(&self, now_ms: u64) -> bool {
        now_ms < self.pair_until
    }

    /// The name heard for the peer the link now runs on, kept for its bond.
    /// A link made with no name heard, as from a directed advertisement,
    /// keeps the name it had.
    fn keep_name(&mut self, who: Identity) {
        let name = core::mem::take(&mut self.heard_name);
        if name.as_bytes().is_empty() {
            return;
        }
        match self.names.iter().position(|(w, _)| *w == who) {
            Some(i) => self.names[i].1 = name,
            None if self.names.len() < nonos_bt_bond::MAX_BONDS => self.names.push((who, name)),
            None => {}
        }
    }

    /// The name kept for a bond, if its device gave one.
    pub fn name_of(&self, who: Identity) -> nonos_bt_proto::Name {
        self.names.iter().find(|(w, _)| *w == who).map_or(nonos_bt_proto::Name::NONE, |k| k.1)
    }
}
