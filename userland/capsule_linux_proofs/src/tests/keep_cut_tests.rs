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

//! A kept home through a hard power cut in the middle of a save, not a
//! Power Off: the run role's keeper sends each record to the keep role's
//! writer (keep/rule.rs) as its client does, chunk by chunk, and the writer
//! feeds the data volume, which links a file only once it is whole. The
//! power goes after every single write to the volume in turn, and the home
//! opened at the next start (keep/open.rs) is the last save that was
//! whole: the one the program was told was kept, or the one after it when
//! the cut came between its last write and the answer.

use std::cell::Cell;
use std::collections::BTreeMap;

use crate::linux::keep::keeper::{Keep, Keeper};
use crate::linux::keep::open::{open_home, standing, Disk, Opened, Unopened};
use crate::linux::keep::record::{hash, Files, FIRST, NONCE};
use crate::linux::keep::rule::{Fault, Heads, Stand, Volume, Writer};
use crate::linux::keep::wire::{
    drop_body, name, put_body, Put, DROP, MAX_BODY, OK, ON_DISK, PUT, PUT_HEAD,
};

const KEY_A: [u8; 32] = [0x52; 32];
const HOME: [u8; 8] = [7; 8];
const MOST: u64 = 1 << 20;
/// Records go to the writer in chunks this small, so a record takes
/// several writes and a cut can fall inside one.
const CHUNK: usize = 13;
const _: () = assert!(CHUNK <= MAX_BODY - PUT_HEAD);

/// The volume's own hash, standing in for SHA-256 here.
fn sum(b: &[u8]) -> [u8; 32] {
    *blake3::hash(b).as_bytes()
}

/// A stream begun: its name, the hash named, its total and what came.
type Stream = (Vec<u8>, [u8; 32], u64, Vec<u8>);

/// The data volume: files linked by name, one stream being fed, and the
/// power that goes before write number `cut_at`.
#[derive(Default)]
struct Vol {
    linked: BTreeMap<Vec<u8>, Vec<u8>>,
    stream: Option<Stream>,
    writes: usize,
    cut_at: Option<usize>,
}

impl Vol {
    fn write(&mut self) -> Result<(), Fault> {
        if self.cut_at.is_some_and(|at| self.writes >= at) {
            self.stream = None;
            return Err(Fault);
        }
        self.writes += 1;
        Ok(())
    }

    /// The power back: what was linked stays, the stream fed is gone.
    fn restart(&mut self) {
        (self.cut_at, self.stream) = (None, None);
    }
}

impl Volume for Vol {
    fn begin(&mut self, name: &[u8], sha: &[u8; 32], total: u64) -> Result<(), Fault> {
        self.write()?;
        if self.stream.is_some() || self.linked.contains_key(name) {
            return Err(Fault);
        }
        self.stream = Some((name.to_vec(), *sha, total, Vec::new()));
        Ok(())
    }
    fn feed(&mut self, chunk: &[u8]) -> Result<(), Fault> {
        self.write()?;
        self.stream.as_mut().ok_or(Fault)?.3.extend_from_slice(chunk);
        Ok(())
    }
    fn end(&mut self, keep: bool) -> Result<(), Fault> {
        self.write()?;
        let (name, sha, total, bytes) = self.stream.take().ok_or(Fault)?;
        if keep && bytes.len() as u64 == total && sum(&bytes) == sha {
            self.linked.insert(name, bytes);
        }
        Ok(())
    }
    fn remove(&mut self, name: &[u8]) -> Result<(), Fault> {
        self.write()?;
        self.linked.remove(name);
        Ok(())
    }
}

impl Heads for Vol {
    fn head(&mut self, name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault> {
        if self.cut_at.is_some_and(|at| self.writes >= at) {
            return Err(Fault);
        }
        Ok(self.linked.get(name).map(|b| b[..want.min(b.len())].to_vec()))
    }
}

impl Disk for Vol {
    fn whole(&mut self, name: &[u8]) -> Result<Option<Vec<u8>>, Fault> {
        Ok(self.linked.get(name).cloned())
    }
}

/// The run role's side of the wire, as keep/client.rs speaks it, answered
/// by the keep role's writer in place of the IPC call.
struct Role<'a> {
    writer: &'a mut Writer,
    vol: &'a mut Vol,
}

impl Keep for Role<'_> {
    fn put(&mut self, kind: u8, seq: u64, sealed: &[u8]) -> bool {
        let (sha, total) = (sum(sealed), sealed.len() as u64);
        let mut at = 0usize;
        loop {
            let chunk = &sealed[at..(at + CHUNK).min(sealed.len())];
            let p = Put { kind, seq, offset: at as u64, total, sha, chunk };
            let body = put_body(&p).expect("a body");
            at += chunk.len();
            match self.writer.answer(self.vol, true, PUT, &body) {
                ON_DISK if at == sealed.len() => return true,
                OK if at < sealed.len() => {}
                _ => return false,
            }
        }
    }
    fn there(&mut self, kind: u8, seq: u64) -> Option<[u8; 32]> {
        self.vol.linked.get(&name(&HOME, kind, seq)).map(|b| hash(b))
    }
    fn drop(&mut self, kind: u8, seq: u64) {
        let _ = self.writer.answer(self.vol, true, DROP, &drop_body(kind, seq));
    }
}

fn nonces(from: &Cell<u64>) -> impl FnMut() -> [u8; NONCE] + '_ {
    move || {
        from.set(from.get() + 1);
        let mut n = [0u8; NONCE];
        n[..8].copy_from_slice(&from.get().to_le_bytes());
        n
    }
}

/// What SimpleX's core does to its home: a write made durable by its fsync,
/// a remove made durable by the next, or a save of the whole.
enum Op {
    Write(&'static [u8], u64, &'static [u8]),
    Remove(&'static [u8]),
    Snapshot,
}

fn ops() -> Vec<Op> {
    vec![
        Op::Write(b"/root/.simplex/simplex_v1_chat.db", 0, b"profile and contacts"),
        Op::Write(b"/root/.simplex/simplex_v1_chat.db-journal", 0, b"journal page"),
        Op::Write(b"/root/.simplex/simplex_v1_chat.db", 20, b" and a message"),
        Op::Remove(b"/root/.simplex/simplex_v1_chat.db-journal"),
        Op::Snapshot,
        Op::Write(b"/root/.simplex/simplex_v1_agent.db", 0, b"queues"),
        Op::Write(b"/root/.simplex/simplex_v1_chat.db", 34, b" and its answer"),
        Op::Snapshot,
        Op::Write(b"/root/.simplex/simplex_v1_agent.db", 6, b" moved"),
    ]
}

/// `op` done on `view` and made durable; whether the keep role took it.
fn run(op: &Op, view: &mut Files, k: &mut Keeper, role: &mut Role<'_>, n: &Cell<u64>) -> bool {
    match op {
        Op::Write(path, at, bytes) => {
            let f = view.entry(path.to_vec()).or_default();
            let end = *at as usize + bytes.len();
            if f.len() < end {
                f.resize(end, 0);
            }
            f[*at as usize..end].copy_from_slice(bytes);
            k.dirty.wrote(path, *at, bytes.len() as u64);
            let data = view[&path[..]].clone();
            k.sync(Some(path), &data, &mut nonces(n), role).is_ok()
        }
        Op::Remove(path) => {
            view.remove(&path[..]);
            k.dirty.removed(path);
            k.sync(None, &[], &mut nonces(n), role).is_ok()
        }
        Op::Snapshot => {
            let kept = k.snapshot(view, &mut nonces(n), role).is_ok();
            if kept {
                k.dirty = Default::default();
            }
            kept
        }
    }
}

fn reopen(vol: &mut Vol) -> Result<Opened, Unopened> {
    let stand = standing(vol, &HOME)?;
    open_home(vol, &HOME, &KEY_A, stand, MOST)
}

/// Every op of the program run with the power going before write `cut`:
/// the views after each op the keep role took, and the view of the op it
/// was in when the power went, if any.
fn walk(cut: Option<usize>) -> (Vol, Vec<Files>, Option<Files>) {
    let mut vol = Vol { cut_at: cut, ..Vol::default() };
    let mut writer = Writer::new(HOME, Stand::default());
    let mut k = Keeper::new(HOME, KEY_A, Stand::default(), FIRST, 0);
    let (mut view, n) = (Files::new(), Cell::new(0));
    let mut taken = vec![Files::new()];
    for op in ops() {
        let ok = run(&op, &mut view, &mut k, &mut Role { writer: &mut writer, vol: &mut vol }, &n);
        if !ok {
            return (vol, taken, Some(view));
        }
        taken.push(view.clone());
    }
    (vol, taken, None)
}

#[test]
fn the_home_comes_back_as_its_last_whole_save_after_a_cut_at_every_write() {
    let (full, whole, none) = walk(None);
    assert!(none.is_none());
    let writes = full.writes;
    assert!(writes > 2 * ops().len(), "records take several writes each: {writes}");
    let mut mid_record = 0;
    for cut in 0..writes {
        let (mut vol, taken, cut_in) = walk(Some(cut));
        vol.restart();
        let o =
            reopen(&mut vol).unwrap_or_else(|e| panic!("cut before write {cut}: refused ({e:?})"));
        let told = taken.last().unwrap();
        let in_it = cut_in.as_ref() == Some(&o.files) && cut_in.as_ref() != Some(told);
        assert!(&o.files == told || in_it, "cut before write {cut}: not the last whole save");
        assert!(whole.contains(&o.files), "cut before write {cut}: a home no save ever was");
        mid_record += usize::from(&o.files == told && cut_in.as_ref().is_some_and(|v| v != told));
    }
    assert!(mid_record > 0, "some cut fell inside a record and lost only that save");
}

/// After a cut the program goes on from the home opened, and every save it
/// makes after is kept: no number used twice, nothing in the way.
#[test]
fn after_a_cut_the_home_goes_on_and_keeps_every_save_after() {
    let (full, _, _) = walk(None);
    for cut in (0..full.writes).step_by(3) {
        let (mut vol, _, _) = walk(Some(cut));
        vol.restart();
        let o = reopen(&mut vol).expect("opens");
        let mut writer =
            Writer::recover(HOME, &mut vol).expect("the writer finds where the home stands");
        let mut k = Keeper::new(HOME, KEY_A, o.stand, o.prev, o.deltas);
        let (mut view, n) = (o.files.clone(), Cell::new(1 << 32));
        let path: &'static [u8] = b"/root/.simplex/simplex_v1_chat.db";
        let more = Op::Write(path, 64, b" after the cut");
        assert!(
            run(&more, &mut view, &mut k, &mut Role { writer: &mut writer, vol: &mut vol }, &n),
            "cut {cut}"
        );
        assert_eq!(reopen(&mut vol).expect("opens again").files, view, "cut {cut}");
    }
}

/// The screen locked while a message is arriving: the lock's save takes
/// the home as it stands, the half-written message with it, and what comes
/// after the lock is kept by the next fsync. Nothing is lost, and no record
/// on the volume holds a byte of the home in the clear.
#[test]
fn a_lock_while_a_message_arrives_loses_nothing_and_writes_nothing_in_the_clear() {
    let mut vol = Vol::default();
    let mut writer = Writer::new(HOME, Stand::default());
    let mut k = Keeper::new(HOME, KEY_A, Stand::default(), FIRST, 0);
    let (mut view, n) = (Files::new(), Cell::new(0));
    let db: &'static [u8] = b"/root/.simplex/simplex_v1_chat.db";
    let journal: &'static [u8] = b"/root/.simplex/simplex_v1_chat.db-journal";
    let mut role = Role { writer: &mut writer, vol: &mut vol };
    assert!(run(&Op::Write(db, 0, b"profile of alice"), &mut view, &mut k, &mut role, &n));
    // A message arriving: its journal and its page written, not yet synced.
    for (path, at, bytes) in
        [(journal, 0u64, &b"journal of the page"[..]), (db, 16, b" message: meet at noon")]
    {
        let f = view.entry(path.to_vec()).or_default();
        let end = at as usize + bytes.len();
        f.resize(f.len().max(end), 0);
        f[at as usize..end].copy_from_slice(bytes);
        k.dirty.wrote(path, at, bytes.len() as u64);
    }
    // The lock's save (keep/run.rs save_now): a snapshot of the home now.
    k.snapshot(&view, &mut nonces(&n), &mut role).expect("the lock's save");
    k.dirty = Default::default();
    assert!(k.settled(), "settled by the lock's save");
    // Under the lock the message's transaction ends and another comes in.
    assert!(run(&Op::Remove(journal), &mut view, &mut k, &mut role, &n));
    assert!(run(
        &Op::Write(db, 38, b" second message: bring the map"),
        &mut view,
        &mut k,
        &mut role,
        &n
    ));
    assert_eq!(reopen(&mut vol).expect("opens").files, view, "nothing lost");
    for (at, bytes) in &vol.linked {
        for plain in [
            &b"alice"[..],
            b"meet at noon",
            b"bring the map",
            b"journal of the page",
            b"simplex_v1",
        ] {
            let found = bytes.windows(plain.len()).any(|w| w == plain);
            assert!(
                !found,
                "{:?} holds {:?} in the clear",
                String::from_utf8_lossy(at),
                String::from_utf8_lossy(plain)
            );
        }
    }
}

/// No file of the Linux personality asks the store to put a file on the
/// disk (the vfs persist call): a home lives in the store's memory
/// (file/private/home.rs), and only the keep role's sealed records reach
/// the data volume.
#[test]
fn nothing_of_the_personality_asks_the_store_to_persist() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).expect("source") {
            let p = e.expect("entry").path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_linux/src");
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(files.len() > 100, "the personality's sources: {}", files.len());
    for f in files {
        let text = std::fs::read_to_string(&f).expect("read");
        for call in ["vfs::persist(", "persist::persist(", "vfs::persist ("] {
            assert!(!text.contains(call), "{} asks the store to persist", f.display());
        }
    }
}
