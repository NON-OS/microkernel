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

//! The one pick Files holds. A pick belongs to the process that asked, by
//! its thread group as the kernel stamps the sender; a frame from any other
//! is refused, and while a pick is open a second ask, from anyone, is
//! refused too. Only the window in front may ask. A read or a write starts
//! where the last one ended. A save is written beside its place under a
//! part name and takes the place of the file only when its last byte is
//! there, so a file cut short is removed and never stands in for one; a
//! file already at that place is written over only when the person said so
//! in Files. A pick ends with its last byte, on `END`, when the person
//! refuses, when the asker is gone, or after `IDLE_MS` without its call.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::*;

/// The store could not do what it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreFailed;

/// Files' own reach into its folders, which the desk drives.
pub trait Store {
    /// Up to `max` bytes of `path` from `offset`.
    fn read(&mut self, path: &str, offset: u64, max: usize) -> Result<Vec<u8>, StoreFailed>;
    /// Whether a file is at `path`.
    fn exists(&mut self, path: &str) -> bool;
    /// A new empty file at `path`, where none is.
    fn create(&mut self, path: &str) -> Result<(), StoreFailed>;
    fn append(&mut self, path: &str, data: &[u8]) -> Result<(), StoreFailed>;
    fn remove(&mut self, path: &str);
    /// The whole file `part` put at `path`, in place of any file there.
    fn finish(&mut self, part: &str, path: &str) -> Result<(), StoreFailed>;
    /// The file at `path` kept after power off, replacing a copy kept
    /// before whole or not at all; Err with the status that says why not.
    fn keep(&mut self, path: &str) -> Result<(), u8>;
}

/// Who sent a frame, as the kernel and the window manager say it: its
/// thread group, whether its window is the one in front, and the name the
/// kernel holds for it. Nothing here comes from the frame.
#[derive(Clone, Copy, Debug)]
pub struct Sender<'a> {
    pub group: u32,
    pub in_front: bool,
    pub name: &'a str,
}

/// What the asker wants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Want {
    /// A file to open, of at most `max` bytes.
    Open { max: u64 },
    /// A file of `total` bytes to save, under the plain name it suggests.
    Save { total: u64, name: String },
    /// The file the asker saved at `path`, to keep after power off.
    Keep { path: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Phase {
    Waiting,
    Open {
        path: String,
        name: String,
        size: u64,
        done: u64,
    },
    Save {
        part: String,
        path: String,
        name: String,
        total: u64,
        done: u64,
    },
    /// The person said yes to a keep, and this is how it went.
    Kept(u8),
    Refused,
}

#[derive(Clone, Debug)]
struct Pick {
    owner: u32,
    who: String,
    want: Want,
    phase: Phase,
    last_ms: u64,
}

/// What Files shows while the person picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Showing<'a> {
    /// The asker, by the name the kernel holds for it.
    pub who: &'a str,
    pub want: &'a Want,
}

/// How a choice in Files went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chose {
    Done,
    /// A file is at that place: Files asks the person before writing over it.
    AskFirst,
    /// Refused with this status, said to the person; the pick waits on.
    Not(u8),
}

#[derive(Default)]
pub struct Desk {
    pick: Option<Pick>,
}

fn reply(op: u8, status: u8, body: &[u8]) -> Vec<u8> {
    pick_frame(op, status, body).unwrap_or_default()
}

fn join(dir: &str, name: &str) -> String {
    format!("{}/{name}", dir.trim_end_matches('/'))
}

impl Desk {
    pub const fn new() -> Desk {
        Desk { pick: None }
    }

    /// The asker's thread group, while a pick is open.
    pub fn owner(&self) -> Option<u32> {
        self.pick.as_ref().map(|p| p.owner)
    }

    /// What to show while the person has not chosen.
    pub fn showing(&self) -> Option<Showing<'_>> {
        let p = self.pick.as_ref().filter(|p| p.phase == Phase::Waiting)?;
        Some(Showing { who: &p.who, want: &p.want })
    }

    /// The reply to one frame from `from` at `now_ms`; empty for one that
    /// is not a pick request at all, which is dropped.
    pub fn call(
        &mut self,
        from: &Sender,
        frame: &[u8],
        now_ms: u64,
        store: &mut dyn Store,
    ) -> Vec<u8> {
        let Some(f) = pick_decode(frame) else {
            return match frame.get(4) {
                Some(&op) if is_pick(frame) => reply(op, E_LEN, &[]),
                _ => Vec::new(),
            };
        };
        if f.status != P_OK {
            return reply(f.op, E_LEN, &[]);
        }
        match f.op {
            ASK_OPEN | ASK_SAVE | ASK_KEEP => self.ask(from, f, now_ms),
            _ => match self.pick.as_mut().filter(|p| p.owner == from.group) {
                None => reply(f.op, E_NOPICK, &[]),
                Some(p) => {
                    p.last_ms = now_ms;
                    self.step(f, store)
                }
            },
        }
    }

    fn ask(&mut self, from: &Sender, f: PickFrame, now_ms: u64) -> Vec<u8> {
        if self.pick.is_some() {
            return reply(f.op, E_BUSY, &[]);
        }
        if !from.in_front || from.group == 0 {
            return reply(f.op, E_UNSEEN, &[]);
        }
        let want = match f.op {
            ASK_OPEN => match ask_open_of(f.body) {
                Some(max) if max > 0 => Want::Open { max },
                Some(_) => return reply(f.op, E_SIZE, &[]),
                None => return reply(f.op, E_LEN, &[]),
            },
            ASK_KEEP => match ask_keep_of(f.body) {
                Some(path) => Want::Keep { path: String::from(path) },
                None => return reply(f.op, E_NAME, &[]),
            },
            _ => match ask_save_of(f.body) {
                None => return reply(f.op, E_LEN, &[]),
                Some((0, _)) => return reply(f.op, E_SIZE, &[]),
                Some((total, name)) => match plain_name(name) {
                    Some(name) => Want::Save { total, name: String::from(name) },
                    None => return reply(f.op, E_NAME, &[]),
                },
            },
        };
        let who = String::from(from.name);
        self.pick =
            Some(Pick { owner: from.group, who, want, phase: Phase::Waiting, last_ms: now_ms });
        reply(f.op, P_OK, &[])
    }

    fn step(&mut self, f: PickFrame, store: &mut dyn Store) -> Vec<u8> {
        let Some(p) = self.pick.as_mut() else { return reply(f.op, E_NOPICK, &[]) };
        match (f.op, &mut p.phase) {
            (STATE, Phase::Refused) => {
                self.pick = None;
                reply(f.op, E_REFUSED, &[])
            }
            (STATE, Phase::Kept(status)) => {
                let status = *status;
                self.pick = None;
                let body = if status == P_OK { kept_body() } else { Vec::new() };
                reply(f.op, status, &body)
            }
            (STATE, Phase::Waiting) => reply(f.op, P_OK, &state_body(None)),
            (STATE, Phase::Open { name, size, .. }) => {
                reply(f.op, P_OK, &state_body(Some((*size, name))))
            }
            (STATE, Phase::Save { name, total, .. }) => {
                reply(f.op, P_OK, &state_body(Some((*total, name))))
            }
            (END, _) => {
                self.end(store);
                reply(f.op, P_OK, &[])
            }
            (READ | WRITE, Phase::Waiting) => reply(f.op, E_NOT_YET, &[]),
            (READ, Phase::Open { .. }) => self.read(f.body, store),
            (WRITE, Phase::Save { .. }) => self.write(f.body, store),
            _ => reply(f.op, E_LEN, &[]),
        }
    }

    fn read(&mut self, body: &[u8], store: &mut dyn Store) -> Vec<u8> {
        let Some(Pick { phase: Phase::Open { path, size, done, .. }, .. }) = self.pick.as_mut()
        else {
            return reply(READ, E_NOPICK, &[]);
        };
        let Some((offset, max)) = read_of(body).filter(|(_, max)| *max > 0) else {
            return reply(READ, E_LEN, &[]);
        };
        if offset != *done {
            return reply(READ, E_ORDER, &[]);
        }
        let want = max.min(usize::try_from(*size - *done).unwrap_or(usize::MAX));
        let got = match store.read(path, *done, want) {
            Ok(b) if !b.is_empty() && b.len() <= want => b,
            _ => {
                self.pick = None;
                return reply(READ, E_IO, &[]);
            }
        };
        *done += got.len() as u64;
        if *done == *size {
            self.pick = None;
        }
        reply(READ, P_OK, &got)
    }

    fn write(&mut self, body: &[u8], store: &mut dyn Store) -> Vec<u8> {
        let Some(Pick { phase: Phase::Save { part, path, total, done, .. }, .. }) =
            self.pick.as_mut()
        else {
            return reply(WRITE, E_NOPICK, &[]);
        };
        let Some((offset, chunk)) = write_of(body) else { return reply(WRITE, E_LEN, &[]) };
        if offset != *done {
            return reply(WRITE, E_ORDER, &[]);
        }
        let end = done.checked_add(chunk.len() as u64).filter(|e| e <= total);
        let status = match end {
            None => E_SIZE,
            Some(_) if store.append(part, chunk).is_err() => E_IO,
            Some(e) => {
                *done = e;
                if e < *total {
                    return reply(WRITE, P_OK, &written_body(e));
                }
                match store.finish(part, path) {
                    Ok(()) => {
                        self.pick = None;
                        return reply(WRITE, P_OK, &written_body(e));
                    }
                    Err(StoreFailed) => E_IO,
                }
            }
        };
        self.end(store);
        reply(WRITE, status, &[])
    }

    /// The person picked `path`, a file of `size` bytes, to open.
    pub fn choose_open(&mut self, path: &str, size: u64) -> Chose {
        let Some(p) = self.pick.as_mut().filter(|p| p.phase == Phase::Waiting) else {
            return Chose::Not(E_NOPICK);
        };
        let Want::Open { max } = p.want else { return Chose::Not(E_NOPICK) };
        let Some(name) = leaf(path) else { return Chose::Not(E_NAME) };
        if size == 0 || size > max {
            return Chose::Not(E_SIZE);
        }
        let (path, name) = (String::from(path), String::from(name));
        p.phase = Phase::Open { path, name, size, done: 0 };
        Chose::Done
    }

    /// The person picked folder `dir` to save in; `replace` when they said
    /// a file already there may be written over.
    pub fn choose_save(&mut self, dir: &str, replace: bool, store: &mut dyn Store) -> Chose {
        let Some(p) = self.pick.as_mut().filter(|p| p.phase == Phase::Waiting) else {
            return Chose::Not(E_NOPICK);
        };
        let Want::Save { total, name } = &p.want else { return Chose::Not(E_NOPICK) };
        let (path, part) = (join(dir, name), join(dir, &format!(".{name}.part")));
        if store.exists(&path) && !replace {
            return Chose::AskFirst;
        }
        store.remove(&part);
        if store.create(&part).is_err() {
            return Chose::Not(E_IO);
        }
        let (name, total) = (name.clone(), *total);
        p.phase = Phase::Save { part, path, name, total, done: 0 };
        Chose::Done
    }

    /// The person said yes to keeping the file asked for: the asker is told
    /// how it went on its next call, and so is the person, by the status.
    pub fn choose_keep(&mut self, store: &mut dyn Store) -> u8 {
        let Some(p) = self.pick.as_mut().filter(|p| p.phase == Phase::Waiting) else {
            return E_NOPICK;
        };
        let Want::Keep { path } = &p.want else { return E_NOPICK };
        let status = match store.keep(path) {
            Ok(()) => P_OK,
            Err(status) => status,
        };
        p.phase = Phase::Kept(status);
        status
    }

    /// The person refused: the asker is told on its next call.
    pub fn refuse(&mut self) {
        if let Some(p) = self.pick.as_mut().filter(|p| p.phase == Phase::Waiting) {
            p.phase = Phase::Refused;
        }
    }

    /// The pick ends when its asker is gone (`alive` false) or has not
    /// called for `IDLE_MS`; true when it ended now.
    pub fn tick(&mut self, now_ms: u64, alive: bool, store: &mut dyn Store) -> bool {
        let Some(p) = self.pick.as_ref() else { return false };
        if alive && now_ms.saturating_sub(p.last_ms) <= IDLE_MS {
            return false;
        }
        self.end(store);
        true
    }

    /// The pick ends; a save not whole is removed.
    fn end(&mut self, store: &mut dyn Store) {
        if let Some(Pick { phase: Phase::Save { part, .. }, .. }) = self.pick.take() {
            store.remove(&part);
        }
    }
}
