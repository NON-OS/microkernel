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

//! Keeping the chats. They are live for the session alone until the person
//! types `/keep`; then the box keeps them and the header says whether they
//! are saved. `/forget` asks first, in plain words, and only Enter forgets
//! the kept chats. The box is asked where they stand when the window starts.

use alloc::string::String;

use nonos_serve_wire::boxed::{
    keep_reply_of, room_of, says, E_IO, FILE_ROOM, KEEP, KEEP_FORGET, KEEP_ON, KEEP_SAVE,
    KEEP_STATE, KEPT_KEPT, SAVED_DONE, SAVED_NEAR_FULL, SAVED_UNFINISHED,
};

use super::box_ask::{BoxAnswer, BoxAsk};
use super::delete::Confirm;
use super::dev_line::Step;
use super::state::Model;

/// How often the box is asked where kept chats stand, so the header follows
/// a save that ends, or one left unfinished, within this long.
pub const KEEP_LOOK_MS: i64 = 10_000;

pub const FORGET_ASK: &str =
    "forget the kept chats on this computer? Enter forgets them, Esc keeps them";

/// The header's word for what the box said of keeping.
pub fn keep_word(kept: u8, saved: u8) -> &'static str {
    match (kept == KEPT_KEPT, saved) {
        (false, _) => "live",
        (true, SAVED_DONE) => "saved",
        (true, SAVED_UNFINISHED) => "not saved yet",
        (true, SAVED_NEAR_FULL) => "saved, nearly out of room",
        (true, _) => "saving",
    }
}

impl Model {
    /// The call made as the window closes while the box keeps the chats: the
    /// core ends with the window, so they go to the disk whole first. None
    /// for chats that live for the session alone.
    pub fn closing(&self) -> Option<BoxAsk> {
        self.holds_kept().then_some(BoxAsk::Keep(KEEP_SAVE))
    }

    /// Whether the box said it keeps the chats of this computer.
    pub fn holds_kept(&self) -> bool {
        !self.home.is_empty() && self.home != "live"
    }

    /// The core ended before it listened, as one with no profile does, but
    /// the box keeps the chats of a profile: it ended for another reason.
    /// The start stops, to be tried again by itself, and no new name is
    /// asked over the kept chats. True: the window must repaint.
    pub fn ended_kept(&mut self, start: &mut super::start::Start) -> bool {
        start.phase = super::start::Phase::Stopped(super::says::KEPT_ENDED);
        self.stopped(super::says::KEPT_ENDED)
    }

    /// At `now`, while the box keeps the chats: asked again where they stand
    /// every KEEP_LOOK_MS, one ask at a time, so "saved" is what the box last
    /// said and never older than that.
    pub fn look_keep(&mut self, now: i64) {
        let asked = self.box_out.iter().any(|a| matches!(a, BoxAsk::Keep(_)));
        if !self.holds_kept() || asked || now.saturating_sub(self.keep_looked) < KEEP_LOOK_MS {
            return;
        }
        self.keep_looked = now;
        self.box_out.push(BoxAsk::Keep(KEEP_STATE));
    }

    /// At `now`, `up` when the core is up: the wait for the channel and the
    /// chat list counted from then, and said past LINK_LONG_MS.
    pub fn note_link(&mut self, now: i64, up: bool) {
        let waiting = up && self.conn != super::focus::Conn::Ready;
        self.link_waited = waiting.then(|| self.link_waited.unwrap_or(now));
        self.link_long =
            self.link_waited.is_some_and(|t| now.saturating_sub(t) >= super::says::LINK_LONG_MS);
    }

    /// The header's word for the channel, with how long it was waited for.
    pub fn link_header(&self) -> &'static str {
        use super::focus::Conn;
        use super::says::{link_words, LINK_DOWN_LONG, LINK_WAITING_LONG};
        match (self.link_long, self.conn) {
            (true, Conn::Offline) => LINK_DOWN_LONG,
            (true, Conn::Waiting) => LINK_WAITING_LONG,
            _ => link_words(self.conn),
        }
    }

    /// `/keep`.
    pub(super) fn keep_on(&mut self) {
        self.box_out.push(BoxAsk::Keep(KEEP_ON));
        self.notice = String::from("keeping the chats on this computer");
    }

    /// `/forget`: asked first.
    pub(super) fn ask_forget(&mut self) {
        self.confirm = Some(Confirm::Forget);
        self.notice = String::from(FORGET_ASK);
    }

    /// Enter on the question `/forget` asked.
    pub(super) fn forget(&mut self) {
        self.box_out.push(BoxAsk::Keep(KEEP_FORGET));
        self.notice = String::from("forgetting the kept chats");
    }

    /// The box answered `ask`.
    pub fn box_answered(&mut self, ask: &BoxAsk, a: &BoxAnswer) {
        if self.box_moved(ask, a) {
            return;
        }
        match ask {
            BoxAsk::Keep(KEEP_ON) if a.op == KEEP && a.status == E_IO => {
                self.notice = String::from(super::says::NOT_KEPT);
            }
            BoxAsk::Keep(_) => self.kept(a),
            BoxAsk::Room => self.room(a),
            BoxAsk::Put { .. } | BoxAsk::Get { .. } | BoxAsk::Drop(_) => {}
        }
    }

    /// The box answered a keep call.
    pub fn kept(&mut self, a: &BoxAnswer) {
        if a.op != KEEP {
            return;
        }
        if !a.ok() {
            self.notice = alloc::format!("the box did not keep the chats: {}", says(a.status));
            return;
        }
        if let Some((kept, saved)) = keep_reply_of(&a.body) {
            let word = keep_word(kept, saved);
            self.say_home(word);
            self.home = String::from(word);
        }
    }

    /// In a development build, a line as the chats leave the session for the
    /// box and one as a save of them is whole, each once until it changes.
    fn say_home(&mut self, word: &str) {
        let was_kept = !self.home.is_empty() && self.home != "live";
        if word != "live" && !was_kept {
            self.say_step(Step::Kept);
        }
        if word.starts_with("saved") && !self.home.starts_with("saved") {
            self.say_step(Step::Saved);
        }
    }

    /// `/room`: how much of the files folder's room is taken.
    pub(super) fn ask_room(&mut self) {
        self.box_out.push(BoxAsk::Room);
    }

    /// The box answered a room call.
    pub fn room(&mut self, a: &BoxAnswer) {
        if a.op != FILE_ROOM {
            return;
        }
        self.notice = match (a.ok(), room_of(&a.body)) {
            (true, Some((used, quota))) => room_words(used, quota),
            _ => alloc::format!("the box did not say its room: {}", says(a.status)),
        };
    }
}

/// `n` bytes in a few plain words.
pub fn bytes_words(n: u64) -> String {
    match n {
        0..1024 => alloc::format!("{n} bytes"),
        1024..1_048_576 => alloc::format!("{} KiB", n / 1024),
        1_048_576..1_073_741_824 => alloc::format!("{} MiB", n / 1_048_576),
        _ => alloc::format!("{} GiB", n / 1_073_741_824),
    }
}

/// The words for the files folder's room.
pub fn room_words(used: u64, quota: u64) -> String {
    let free = quota.saturating_sub(used);
    alloc::format!(
        "files take {} of {}; {} free",
        bytes_words(used),
        bytes_words(quota),
        bytes_words(free)
    )
}
