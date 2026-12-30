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

//! The paired window's file calls on the run role (nonos_serve_wire's box
//! wire), answered over the core's files folder with no I/O of its own: a
//! put is made whole before the core is told its path, a part put is never
//! read, and nothing passes the folder's room.

use alloc::vec::Vec;

use nonos_serve_wire::boxed::{
    drop_of, get_of, keep_of, name_ok, put_of, room_body, B_OK, E_EXIST, E_FULL, E_IO, E_LEN,
    E_NAME, E_NOENT, E_NOHOME, E_SEQ, FILES_DIR, FILE_DROP, FILE_GET, FILE_PUT, FILE_ROOM, KEEP,
    KEEP_FORGET, KEEP_ON, KEEP_SAVE,
};

/// The most the files folder of a chat holds.
pub const FILES_ROOM: u64 = 64 * 1024 * 1024;
/// The most files put at once, each not yet whole.
pub const PUTS_MAX: usize = 4;

/// The folder could not be asked, or did not do what it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault;

/// The files folder, as the answer needs it.
pub trait Files {
    /// The length of `name`, None when it is not there.
    fn size(&mut self, name: &[u8]) -> Result<Option<u64>, Fault>;
    /// Make `name`, empty; never over one that is there.
    fn create(&mut self, name: &[u8]) -> Result<(), Fault>;
    fn append(&mut self, name: &[u8], bytes: &[u8]) -> Result<(), Fault>;
    fn read(&mut self, name: &[u8], offset: u64, len: usize) -> Result<Vec<u8>, Fault>;
    fn remove(&mut self, name: &[u8]) -> Result<(), Fault>;
    /// The bytes every file in the folder holds.
    fn used(&mut self) -> Result<u64, Fault>;
}

/// The run's kept home, as the KEEP call needs it (keep/run.rs).
pub trait Keeping {
    /// Whether the chats are kept and how the last save went: the reply's
    /// `kept u8 | saved u8`.
    fn state(&mut self) -> [u8; 2];
    /// Keep the home from now on, its whole on the disk before this returns.
    fn keep(&mut self) -> Result<(), Fault>;
    /// Keep it no more, and take what the disk holds of it away.
    fn forget(&mut self) -> Result<(), Fault>;
    /// Its whole on the disk now, if it is kept: its window is closing.
    fn save(&mut self) -> Result<(), Fault>;
}

/// The puts begun and not yet whole: each name with the total it named.
#[derive(Default)]
pub struct Puts(Vec<(Vec<u8>, u64)>);

impl Puts {
    pub const fn new() -> Puts {
        Puts(Vec::new())
    }

    fn total_of(&self, name: &[u8]) -> Option<u64> {
        self.0.iter().find(|(n, _)| n == name).map(|(_, t)| *t)
    }

    fn end(&mut self, name: &[u8]) {
        self.0.retain(|(n, _)| n != name);
    }

    /// The room the puts not yet whole still hold back.
    fn held(&self) -> u64 {
        self.0.iter().map(|(_, t)| *t).fold(0, u64::saturating_add)
    }
}

/// The status of a call and the body of its reply.
pub type Answer = (u8, Vec<u8>);

fn refused(status: u8) -> Answer {
    (status, Vec::new())
}

/// A run with no home of its own has no private `/root`: its files folder
/// would be in the shared tree, which the core cannot write and whose
/// listing the personality keeps (file/store/listed.rs), so a placed file
/// could go unseen. Its file calls are refused, and so is keeping a home
/// it does not have.
pub fn answer_in(
    files: Option<&mut dyn Files>,
    keeping: &mut dyn Keeping,
    puts: &mut Puts,
    op: u8,
    body: &[u8],
) -> Answer {
    match files {
        _ if op == KEEP => keep(keeping, files.is_some(), body),
        Some(f) => answer(f, puts, op, body),
        None => refused(E_NOHOME),
    }
}

/// The KEEP call: what was asked done, then where the home stands.
fn keep(keeping: &mut dyn Keeping, home: bool, body: &[u8]) -> Answer {
    let done = match keep_of(body) {
        Some(KEEP_ON) if !home => return refused(E_NOHOME),
        Some(KEEP_ON) => keeping.keep(),
        Some(KEEP_FORGET) => keeping.forget(),
        Some(KEEP_SAVE) => keeping.save(),
        Some(_) => Ok(()),
        None => return refused(E_LEN),
    };
    match done {
        Ok(()) => (B_OK, keeping.state().to_vec()),
        Err(Fault) => refused(E_IO),
    }
}

pub fn answer(files: &mut dyn Files, puts: &mut Puts, op: u8, body: &[u8]) -> Answer {
    match op {
        FILE_PUT => put_of(body).map_or(refused(E_LEN), |p| put(files, puts, p)),
        FILE_GET => get_of(body).map_or(refused(E_LEN), |(o, m, n)| get(files, puts, o, m, n)),
        FILE_ROOM if body.is_empty() => match files.used() {
            Ok(used) => (B_OK, room_body(used, FILES_ROOM).to_vec()),
            Err(Fault) => refused(E_IO),
        },
        FILE_DROP => drop_of(body).map_or(refused(E_LEN), |n| drop(files, puts, n)),
        _ => refused(E_LEN),
    }
}

fn put(files: &mut dyn Files, puts: &mut Puts, p: nonos_serve_wire::boxed::Put<'_>) -> Answer {
    if !name_ok(p.name) {
        return refused(E_NAME);
    }
    if p.offset == 0 {
        if puts.total_of(p.name).is_some() {
            return refused(E_SEQ);
        }
        match files.size(p.name) {
            Ok(Some(_)) => return refused(E_EXIST),
            Ok(None) => {}
            Err(Fault) => return refused(E_IO),
        }
        let Ok(used) = files.used() else { return refused(E_IO) };
        let room = used.saturating_add(puts.held()).saturating_add(p.total);
        if room > FILES_ROOM {
            return refused(E_FULL);
        }
        if puts.0.len() >= PUTS_MAX {
            return refused(nonos_serve_wire::boxed::E_BUSY);
        }
        if files.create(p.name).is_err() {
            return refused(E_IO);
        }
        puts.0.push((p.name.to_vec(), p.total));
    } else {
        if puts.total_of(p.name) != Some(p.total) {
            return refused(E_SEQ);
        }
        match files.size(p.name) {
            Ok(Some(at)) if at == p.offset => {}
            Ok(_) => return refused(E_SEQ),
            Err(Fault) => return refused(E_IO),
        }
    }
    if files.append(p.name, p.chunk).is_err() {
        // What was written stays a part put; the window drops it.
        return refused(E_IO);
    }
    if !p.last() {
        return (B_OK, Vec::new());
    }
    puts.end(p.name);
    let mut path = Vec::with_capacity(FILES_DIR.len() + 1 + p.name.len());
    path.extend_from_slice(FILES_DIR.as_bytes());
    path.push(b'/');
    path.extend_from_slice(p.name);
    (B_OK, path)
}

fn get(files: &mut dyn Files, puts: &Puts, offset: u64, max: usize, name: &[u8]) -> Answer {
    if !name_ok(name) {
        return refused(E_NAME);
    }
    if puts.total_of(name).is_some() {
        return refused(E_NOENT);
    }
    let total = match files.size(name) {
        Ok(Some(t)) => t,
        Ok(None) => return refused(E_NOENT),
        Err(Fault) => return refused(E_IO),
    };
    let len = usize::try_from(total.saturating_sub(offset)).unwrap_or(usize::MAX).min(max);
    let mut out = Vec::with_capacity(8 + len);
    out.extend_from_slice(&total.to_le_bytes());
    if len > 0 {
        match files.read(name, offset, len) {
            Ok(bytes) if bytes.len() == len => out.extend_from_slice(&bytes),
            _ => return refused(E_IO),
        }
    }
    (B_OK, out)
}

fn drop(files: &mut dyn Files, puts: &mut Puts, name: &[u8]) -> Answer {
    if !name_ok(name) {
        return refused(E_NAME);
    }
    match files.size(name) {
        Ok(Some(_)) => {}
        Ok(None) => return refused(E_NOENT),
        Err(Fault) => return refused(E_IO),
    }
    if files.remove(name).is_err() {
        return refused(E_IO);
    }
    puts.end(name);
    (B_OK, Vec::new())
}
