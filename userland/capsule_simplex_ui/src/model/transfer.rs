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

//! A file from this computer attached to the open chat, and a received one
//! saved where the person picks, through Files (pick_ask.rs) and the core's
//! box (box_ask.rs). The window holds no file right: the person picks in
//! Files, which hands over that one file. For an attach the box's room is
//! asked first and said, the pick is held to it, and the file goes into the
//! box a chunk at a time with its progress in the header; for a save the
//! box's copy comes out a chunk at a time into the place picked. Either is
//! one at a time; /cancel or Esc stops it, and a file the box holds is
//! dropped once it is saved or the save is cancelled.

use alloc::format;
use alloc::string::String;

use nonos_pick_wire::{plain_name, says, state_of, written_of, E_NOPICK, E_REFUSED, P_OK};
use nonos_serve_wire::boxed::{got_of, room_of, says as box_says, GET_MAX};

use super::box_ask::{BoxAnswer, BoxAsk};
use super::box_file::safe_name;
use super::keep::bytes_words;
use super::pick_ask::{PickAnswer, PickAsk};
use super::state::Model;
use crate::proto::chat_ref::ChatRef;
use crate::proto::cmd::Cmd;
use crate::proto::file::FileState;

/// The largest file the window attaches, whatever room the box has.
pub const ATTACH_MAX: u64 = 1 << 30;
/// How often Files is asked whether the person has picked.
pub const POLL_MS: u64 = 500;

pub const BUSY: &str = "a file is already moving; /cancel stops it";
pub const NO_FILES: &str =
    "Files is not open: choose File, then Open Files, in the menu bar, then come back here; the file waits two minutes, Esc stops it";
pub const NOT_OPENED: &str = "Files did not open in two minutes; nothing was picked";
/// How long an ask waits for Files to be opened.
pub const KEEP_MS: u64 = 120_000;
pub const FILES_GONE: &str = "Files closed before the file was whole; nothing was kept";
pub const NOT_PICKED: &str = "no file was picked";
pub const LET_GO: &str = "Files let the pick go; ask again";
pub const NO_ROOM: &str = "no room left for files; nothing was sent";
pub const NO_RECEIVED: &str = "no file in this chat is received yet; /save takes an offered one";
pub const PICK_IN_FILES: &str = "pick the file in Files: Enter picks it, Esc says no";
pub const PLACE_IN_FILES: &str = "pick the folder in Files: Ctrl+Enter saves there, Esc says no";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Attach,
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The box's room is asked, before anything is picked.
    Room,
    /// Files is asked to open a pick.
    Asking,
    /// Files was not open: the ask waits for it, and is made again once
    /// the window is in front again.
    NoFiles,
    /// The person picks in Files.
    Waiting,
    /// The bytes move.
    Moving,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub doing: Doing,
    pub phase: Phase,
    pub chat: ChatRef,
    /// The pid of the Files the pick was made in.
    pub files: u32,
    /// The plain name the person sees, and the name it has in the box.
    pub name: String,
    pub box_name: String,
    pub total: u64,
    pub done: u64,
    pub free: u64,
    pub polled_ms: u64,
    /// When the ask began to wait for Files to be opened.
    pub waited_from_ms: u64,
}

impl Model {
    /// `/attach`: the box's room first, then a pick in Files.
    pub(super) fn attach(&mut self) {
        let Some(chat) = self.selected else { return };
        if self.transfer.is_some() {
            self.notice = String::from(BUSY);
            return;
        }
        self.transfer = Some(Transfer::new(Doing::Attach, Phase::Room, chat));
        self.box_out.push(BoxAsk::Room);
        self.notice = String::from("asking the box how much room its files have");
    }

    /// `/saveas`: the newest file received in the open chat, saved where
    /// the person picks in Files.
    pub(super) fn save_as(&mut self) {
        let Some(chat) = self.selected else { return };
        if self.transfer.is_some() {
            self.notice = String::from(BUSY);
            return;
        }
        let got = self.current().and_then(|c| {
            c.items
                .iter()
                .rev()
                .find_map(|i| i.file.as_ref().filter(|f| f.state == FileState::Received))
        });
        let Some(f) = got.cloned() else {
            self.notice = String::from(NO_RECEIVED);
            return;
        };
        let fallback = format!("file-{}", f.id);
        let Some(box_name) = safe_name(&f.name).or_else(|| safe_name(&fallback)) else { return };
        let name = plain_name(box_name.as_bytes()).map_or(fallback, String::from);
        let total = u64::try_from(f.size).unwrap_or(0);
        let mut t = Transfer::new(Doing::Save, Phase::Asking, chat);
        (t.name, t.box_name, t.total) = (name.clone(), box_name, total);
        self.transfer = Some(t);
        self.pick_out.push(PickAsk::Save(total, name));
    }

    /// `/cancel` or Esc: the pick ends, and a file put in the box for it, or
    /// kept there for a save, is dropped. False when nothing moves.
    pub(super) fn cancel_transfer(&mut self) -> bool {
        let Some(t) = self.transfer.take() else { return false };
        if !matches!(t.phase, Phase::Room | Phase::NoFiles) {
            self.pick_out.push(PickAsk::End);
        }
        let dropped = match t.doing {
            Doing::Attach => t.done > 0,
            Doing::Save => true,
        };
        if dropped {
            self.box_out.push(BoxAsk::Drop(t.box_name));
        }
        self.notice = String::from(match t.doing {
            Doing::Attach => "cancelled; nothing was sent",
            Doing::Save => "cancelled; nothing was saved",
        });
        true
    }

    /// Files is asked again whether the person has picked, every POLL_MS.
    /// The ask waiting for Files is made again, once the window is in front
    /// and no sooner than POLL_MS, until KEEP_MS has gone.
    pub fn transfer_tick(&mut self, now_ms: u64) {
        let in_front = self.in_front;
        let Some(t) = self.transfer.as_mut() else { return };
        let due = now_ms.saturating_sub(t.polled_ms) >= POLL_MS;
        match t.phase {
            Phase::Waiting if due && !self.pick_out.contains(&PickAsk::State) => {
                t.polled_ms = now_ms;
                self.pick_out.push(PickAsk::State);
            }
            Phase::NoFiles => {
                if t.waited_from_ms == 0 {
                    t.waited_from_ms = now_ms.max(1);
                }
                if now_ms.saturating_sub(t.waited_from_ms) > KEEP_MS {
                    return self.stop(NOT_OPENED);
                }
                if in_front && due {
                    (t.phase, t.polled_ms) = (Phase::Asking, now_ms);
                    let ask = ask_of(t);
                    self.pick_out.push(ask);
                }
            }
            _ => {}
        }
    }

    /// The transfer ends with these words.
    fn stop(&mut self, words: &str) {
        self.transfer = None;
        self.notice = String::from(words);
    }

    /// Files answered `ask`; None when Files is not there or did not answer.
    pub fn pick_answered(&mut self, ask: &PickAsk, a: Option<&PickAnswer>) {
        let Some(t) = self.transfer.clone() else { return };
        if matches!(ask, PickAsk::End) {
            return;
        }
        let a = match a {
            None if t.phase == Phase::Asking => return self.no_files(),
            None => return self.lost_files(&t),
            Some(a) if t.phase != Phase::Asking && a.pid != t.files => return self.lost_files(&t),
            Some(a) => a,
        };
        if a.status != P_OK {
            let words = match (a.status, t.phase) {
                (E_REFUSED, _) => NOT_PICKED,
                (E_NOPICK, Phase::Waiting) => LET_GO,
                (s, _) => says(s),
            };
            if t.phase == Phase::Moving {
                return self.give_up(&t, words);
            }
            return self.stop(words);
        }
        match ask {
            PickAsk::Open(_) | PickAsk::Save(..) => self.picking(a.pid),
            PickAsk::State => self.picked(&t, &a.body),
            PickAsk::Read(offset) => self.read_in(&t, *offset, &a.body),
            PickAsk::Write(..) => self.written(&t, &a.body),
            PickAsk::End => {}
        }
    }

    /// Files is not open: the ask is kept for it, with the way to open it.
    fn no_files(&mut self) {
        let Some(t) = self.transfer.as_mut() else { return };
        t.phase = Phase::NoFiles;
        self.notice = String::from(NO_FILES);
    }

    fn picking(&mut self, files: u32) {
        let Some(t) = self.transfer.as_mut() else { return };
        (t.phase, t.files) = (Phase::Waiting, files);
        self.notice = String::from(match t.doing {
            Doing::Attach => PICK_IN_FILES,
            Doing::Save => PLACE_IN_FILES,
        });
    }

    /// What STATE said: still waiting, or chosen.
    fn picked(&mut self, t: &Transfer, body: &[u8]) {
        let Some(chosen) = state_of(body) else { return self.give_up(t, says(1)) };
        let Some((size, name)) = chosen else { return };
        let mut t = t.clone();
        t.phase = Phase::Moving;
        match t.doing {
            Doing::Attach if size > t.free => {
                self.pick_out.push(PickAsk::End);
                let words = format!(
                    "{} is larger than the room left ({} free)",
                    crate::proto::clean::quoted(name),
                    bytes_words(t.free)
                );
                return self.stop(&words);
            }
            Doing::Attach => {
                let fallback = String::from("file");
                t.box_name = safe_name(name).unwrap_or(fallback);
                (t.name, t.total) = (String::from(name), size);
                self.pick_out.push(PickAsk::Read(0));
            }
            Doing::Save => {
                let max = GET_MAX as u32;
                self.box_out.push(BoxAsk::Get { offset: 0, max, name: t.box_name.clone() });
            }
        }
        self.notice = progress(&t);
        self.transfer = Some(t);
    }

    /// A chunk read from Files goes on into the box.
    fn read_in(&mut self, t: &Transfer, offset: u64, chunk: &[u8]) {
        if offset != t.done || chunk.is_empty() {
            return self.give_up(t, says(6));
        }
        let ask =
            BoxAsk::Put { offset, total: t.total, name: t.box_name.clone(), chunk: chunk.to_vec() };
        self.box_out.push(ask);
    }

    /// Files wrote a chunk of a save.
    fn written(&mut self, t: &Transfer, body: &[u8]) {
        let Some(n) = written_of(body).filter(|n| *n > t.done && *n <= t.total) else {
            return self.give_up(t, says(7));
        };
        let mut t = t.clone();
        t.done = n;
        if n == t.total {
            self.box_out.push(BoxAsk::Drop(t.box_name.clone()));
            let words =
                format!("{} is saved where you picked", crate::proto::clean::quoted(&t.name));
            return self.stop(&words);
        }
        let max = GET_MAX as u32;
        self.box_out.push(BoxAsk::Get { offset: n, max, name: t.box_name.clone() });
        self.notice = progress(&t);
        self.transfer = Some(t);
    }

    /// The box answered a call a transfer made; false for one it did not.
    pub(super) fn box_moved(&mut self, ask: &BoxAsk, a: &BoxAnswer) -> bool {
        let Some(t) = self.transfer.clone() else { return false };
        match (ask, t.phase) {
            (BoxAsk::Room, Phase::Room) => self.roomed(t, a),
            (BoxAsk::Put { offset, chunk, .. }, Phase::Moving) => {
                self.put_in(t, a, *offset, chunk.len())
            }
            (BoxAsk::Get { offset, .. }, Phase::Moving) => self.got_out(t, a, *offset),
            _ => return false,
        }
        true
    }

    fn roomed(&mut self, mut t: Transfer, a: &BoxAnswer) {
        let Some((used, quota)) = room_of(&a.body).filter(|_| a.ok()) else {
            let words = format!("the box did not say its room: {}", box_says(a.status));
            return self.stop(&words);
        };
        t.free = quota.saturating_sub(used);
        if t.free == 0 {
            return self.stop(NO_ROOM);
        }
        t.phase = Phase::Asking;
        self.pick_out.push(ask_of(&t));
        self.notice = format!("files have {} free; pick the file in Files", bytes_words(t.free));
        self.transfer = Some(t);
    }

    fn put_in(&mut self, mut t: Transfer, a: &BoxAnswer, offset: u64, len: usize) {
        if !a.ok() {
            self.pick_out.push(PickAsk::End);
            let words = format!("nothing was sent: {}", box_says(a.status));
            if t.done > 0 {
                self.box_out.push(BoxAsk::Drop(t.box_name.clone()));
            }
            return self.stop(&words);
        }
        t.done = offset + len as u64;
        if t.done == t.total {
            self.outbox.push(Cmd::SendFile(t.chat, t.box_name.clone()));
            let words = format!("sending {}", crate::proto::clean::quoted(&t.name));
            return self.stop(&words);
        }
        self.pick_out.push(PickAsk::Read(t.done));
        self.notice = progress(&t);
        self.transfer = Some(t);
    }

    fn got_out(&mut self, t: Transfer, a: &BoxAnswer, offset: u64) {
        let got = got_of(&a.body).filter(|_| a.ok());
        match got {
            Some((total, bytes)) if total == t.total && offset == t.done && !bytes.is_empty() => {
                self.pick_out.push(PickAsk::Write(offset, bytes.to_vec()));
            }
            Some(_) => self.give_up(&t, "the box's copy is not the size the chat said"),
            None => {
                let words = format!("the box did not give the file: {}", box_says(a.status));
                self.give_up(&t, &words);
            }
        }
    }

    /// The box did not answer a call a transfer made.
    pub fn box_failed(&mut self, ask: &BoxAsk) {
        if let (Some(t), BoxAsk::Put { .. } | BoxAsk::Get { .. }) = (self.transfer.clone(), ask) {
            self.give_up(&t, "the box did not answer; nothing was kept");
        }
    }

    /// The transfer stops mid-way: the pick ends, and a file half put in the
    /// box is dropped.
    fn give_up(&mut self, t: &Transfer, words: &str) {
        self.pick_out.push(PickAsk::End);
        if t.doing == Doing::Attach && t.done > 0 {
            self.box_out.push(BoxAsk::Drop(t.box_name.clone()));
        }
        self.stop(words);
    }

    /// Files went away, or a Files started again answered.
    fn lost_files(&mut self, t: &Transfer) {
        if t.doing == Doing::Attach && t.done > 0 {
            self.box_out.push(BoxAsk::Drop(t.box_name.clone()));
        }
        self.stop(FILES_GONE);
    }
}

impl Transfer {
    fn new(doing: Doing, phase: Phase, chat: ChatRef) -> Transfer {
        let (name, box_name) = (String::new(), String::new());
        Transfer {
            doing,
            phase,
            chat,
            files: 0,
            name,
            box_name,
            total: 0,
            done: 0,
            free: 0,
            polled_ms: 0,
            waited_from_ms: 0,
        }
    }
}

/// The ask a transfer makes of Files.
fn ask_of(t: &Transfer) -> PickAsk {
    match t.doing {
        Doing::Attach => PickAsk::Open(t.free.min(ATTACH_MAX)),
        Doing::Save => PickAsk::Save(t.total, t.name.clone()),
    }
}

/// How far a file has moved, for the header.
pub fn progress(t: &Transfer) -> String {
    let pct = (t.done.saturating_mul(100)).checked_div(t.total).unwrap_or(0);
    let verb = if t.doing == Doing::Attach { "sending" } else { "saving" };
    format!("{verb} {}: {pct}% of {}", crate::proto::clean::quoted(&t.name), bytes_words(t.total))
}
