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
//! Keeping one answer on the disk when the file store answers late. One
//! late answer of vfs used to lose a choice the person made: the persist
//! arrived and was done, but its reply came after the call had given up,
//! and setup said the choice was not kept. Here each round first asks the
//! disk what it holds; the file is written again only when the disk does
//! not hold it already, and the answer is said kept only once the disk
//! says it keeps these very bytes. A round that gets no answer is tried
//! again until BOUND_MS; past it, the answer is said not kept.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::KeptAs;

/// How long a keep is tried before it is said not kept: the screen that
/// asks says so while it lasts (render/screens/local_software.rs).
pub const BOUND_MS: u64 = 60_000;
/// The rest between two rounds.
pub const GAP_MS: u64 = 1_000;

/// A call the store did not answer in time, or refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoAnswer;

/// The calls a keep makes. Each says what came back.
pub trait Disk {
    /// The bytes of `path` as the store holds them now.
    fn read(&mut self, path: &[u8]) -> Result<Vec<u8>, NoAnswer>;
    /// How the disk keeps `name` of folder `dir`: None when it keeps none.
    fn kept(&mut self, dir: &[u8], name: &[u8]) -> Result<Option<KeptAs>, NoAnswer>;
    fn unlink(&mut self, path: &[u8]) -> Result<(), NoAnswer>;
    fn mkdir(&mut self, path: &[u8]) -> Result<(), NoAnswer>;
    fn write(&mut self, path: &[u8], bytes: &[u8]) -> Result<(), NoAnswer>;
    fn persist(&mut self, path: &[u8]) -> Result<(), NoAnswer>;
}

/// Where a keep stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Going,
    Kept,
    NotKept,
}

/// One answer being kept at `path`, as `bytes`.
#[derive(Clone, Debug)]
pub struct Sure {
    path: Vec<u8>,
    bytes: Vec<u8>,
    began: u64,
    next: u64,
    /// This process wrote the file, or asked to: when the store reads these
    /// bytes back, it owns them and persists them without writing again.
    wrote: bool,
    /// Kept on the disk; false: held in the store only, for the installer.
    disk: bool,
    pub rounds: u32,
    pub stand: Stand,
}

impl Sure {
    pub fn new(path: &[u8], bytes: &[u8], now: u64) -> Sure {
        Sure {
            path: path.to_vec(),
            bytes: bytes.to_vec(),
            began: now,
            next: now,
            wrote: false,
            disk: true,
            rounds: 0,
            stand: Stand::Going,
        }
    }

    /// `bytes` held at `path` in the store and not kept on the disk: what
    /// the installer carries. Held once the store reads them back.
    pub fn held(path: &[u8], bytes: &[u8], now: u64) -> Sure {
        Sure { disk: false, ..Sure::new(path, bytes, now) }
    }

    /// When the next round is due.
    pub fn due(&self) -> u64 {
        self.next
    }

    /// A round, when one is due at `now`.
    pub fn step(&mut self, d: &mut impl Disk, now: u64) -> Stand {
        if self.stand != Stand::Going || now < self.next {
            return self.stand;
        }
        self.rounds += 1;
        if self.holds(d) {
            self.stand = Stand::Kept;
        } else if now.saturating_sub(self.began) >= BOUND_MS {
            self.stand = Stand::NotKept;
        } else if self.put(d) && self.holds(d) {
            self.stand = Stand::Kept;
        } else {
            self.next = now.saturating_add(GAP_MS);
        }
        self.stand
    }

    /// Rounds until the keep is decided, `now` the clock and `rest` what
    /// waits between them.
    pub fn run(
        &mut self,
        d: &mut impl Disk,
        mut now: impl FnMut() -> u64,
        mut rest: impl FnMut(),
    ) -> bool {
        loop {
            match self.step(d, now()) {
                Stand::Going => rest(),
                stand => return stand == Stand::Kept,
            }
        }
    }

    /// Whether the disk keeps these bytes at the path: the store reads
    /// them back, and the disk keeps the file as it is now.
    fn holds(&self, d: &mut impl Disk) -> bool {
        let (dir, name) = split(&self.path);
        d.read(&self.path).is_ok_and(|b| b == self.bytes)
            && (!self.disk || d.kept(dir, name) == Ok(Some(KeptAs::Same)))
    }

    /// Write the file, unless this process already wrote these bytes, and
    /// ask the disk to keep it. A file loaded from an earlier boot belongs
    /// to nobody, and only its owner may persist it, so it is unlinked first.
    fn put(&mut self, d: &mut impl Disk) -> bool {
        let ours = self.wrote && d.read(&self.path).is_ok_and(|b| b == self.bytes);
        if !ours {
            let _ = d.unlink(&self.path);
            for at in parents(&self.path) {
                let _ = d.mkdir(at);
            }
            // A write whose answer is lost may have been done: the next
            // round reads the bytes back and persists them as written.
            self.wrote = true;
            if d.write(&self.path, &self.bytes).is_err() {
                return false;
            }
        }
        !self.disk || d.persist(&self.path).is_ok()
    }
}

/// The folder of `path` and its name in it.
pub fn split(path: &[u8]) -> (&[u8], &[u8]) {
    match path.iter().rposition(|&b| b == b'/') {
        Some(0) => (b"/", &path[1..]),
        Some(i) => (&path[..i], &path[i + 1..]),
        None => (b"/", path),
    }
}

/// Every folder above `path`, the outermost first: /a, /a/b for /a/b/c.
pub fn parents(path: &[u8]) -> impl Iterator<Item = &[u8]> {
    path.iter().enumerate().skip(1).filter(|&(_, &b)| b == b'/').map(move |(i, _)| &path[..i])
}

/// The file store of this process.
pub struct Vfs(pub u32);

impl Disk for Vfs {
    fn read(&mut self, path: &[u8]) -> Result<Vec<u8>, NoAnswer> {
        nonos_app_skeleton::clients::vfs::read_file(self.0, path, 64 * 1024).map_err(|_| NoAnswer)
    }
    fn kept(&mut self, dir: &[u8], name: &[u8]) -> Result<Option<KeptAs>, NoAnswer> {
        let all = nonos_app_skeleton::clients::vfs::kept_in(self.0, dir).map_err(|_| NoAnswer)?;
        Ok(all.into_iter().find(|(n, _)| n == name).map(|(_, how)| how))
    }
    fn unlink(&mut self, path: &[u8]) -> Result<(), NoAnswer> {
        nonos_app_skeleton::clients::vfs::unlink(self.0, path).map_err(|_| NoAnswer)
    }
    fn mkdir(&mut self, path: &[u8]) -> Result<(), NoAnswer> {
        nonos_app_skeleton::clients::vfs::mkdir(self.0, path).map_err(|_| NoAnswer)
    }
    fn write(&mut self, path: &[u8], bytes: &[u8]) -> Result<(), NoAnswer> {
        nonos_app_skeleton::clients::vfs::write_file(self.0, path, bytes).map_err(|_| NoAnswer)
    }
    fn persist(&mut self, path: &[u8]) -> Result<(), NoAnswer> {
        nonos_app_skeleton::clients::vfs::persist(self.0, path).map_err(|_| NoAnswer)
    }
}

/// Keep `bytes` at `path` now, waiting up to BOUND_MS: for a keep made
/// as review commits, where no screen waits on it.
pub fn keep_now(path: &[u8], bytes: &[u8]) -> bool {
    now_run(Sure::new(path, bytes, uptime()))
}

/// Hold `bytes` at `path` in the store now, for the installer, waiting up
/// to BOUND_MS.
pub fn hold_now(path: &[u8], bytes: &[u8]) -> bool {
    now_run(Sure::held(path, bytes, uptime()))
}

fn uptime() -> u64 {
    nonos_libc::mk_uptime_ms().max(0) as u64
}

fn now_run(mut sure: Sure) -> bool {
    let now = uptime;
    let mut d = Vfs(nonos_libc::mk_getpid());
    sure.run(&mut d, now, || {
        let _ = nonos_libc::mk_yield();
    })
}
