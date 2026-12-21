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

//! Host stand-ins for the vfs `read_file` and `lookup` of `nonos_app_skeleton`, over fixtures.

pub mod vfs {
    // Replaces app_skeleton/src/clients/vfs/read_file.rs, which opens the path
    // over IPC and reads chunks until a short read or until max_bytes are
    // held. What it promises is kept: the same path check, an error when the
    // open fails (here, no fixture), and a file longer than max_bytes handed
    // back cut to max_bytes, Ok, since the real loop stops there. lookup
    // replaces stat.rs, which asks OP_STAT over IPC: Ok(None) when nothing is
    // there, the length of a file otherwise, or the answer a test set.
    #[cfg(feature = "nonos-staged-load")]
    pub use crate::stream::VfsStream;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    pub type ReadCall = (u32, Vec<u8>, u32);
    type Answer = Result<Option<(u64, bool)>, &'static str>;

    thread_local! {
        static FILES: RefCell<BTreeMap<Vec<u8>, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
        static READS: RefCell<Vec<ReadCall>> = const { RefCell::new(Vec::new()) };
        static LOOKUPS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
        static GROWN: RefCell<BTreeMap<Vec<u8>, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
        static HANDED: Cell<u64> = const { Cell::new(0) };
        static ANSWERED: RefCell<BTreeMap<Vec<u8>, Answer>> = const { RefCell::new(BTreeMap::new()) };
    }

    pub fn read_file(owner_pid: u32, path: &[u8], max_bytes: u32) -> Result<Vec<u8>, &'static str> {
        READS.with(|r| r.borrow_mut().push((owner_pid, path.to_vec(), max_bytes)));
        if path.is_empty() || path.len() > 255 {
            return Err("vfs path invalid");
        }
        let blob = FILES.with(|f| match f.borrow().get(path) {
            Some(data) => Ok(data[..data.len().min(max_bytes as usize)].to_vec()),
            None => Err("vfs open failed"),
        })?;
        HANDED.with(|h| h.set(h.get() + blob.len() as u64));
        Ok(blob)
    }

    /// The length of the file at `path`, Ok(None) when none is there.
    ///
    /// # Errors
    ///
    /// An invalid path, as stat.rs refuses it, or one set by `fail_lookup`.
    pub fn lookup(_owner_pid: u32, path: &[u8]) -> Result<Option<(u64, bool)>, &'static str> {
        LOOKUPS.with(|l| l.borrow_mut().push(path.to_vec()));
        if path.is_empty() || path.len() > 255 {
            return Err("vfs path invalid");
        }
        if let Some(answer) = ANSWERED.with(|o| o.borrow().get(path).copied()) {
            return answer;
        }
        let found = FILES.with(|f| f.borrow().get(path).map(|d| (d.len() as u64, false)));
        if let Some(later) = GROWN.with(|g| g.borrow_mut().remove(path)) {
            put(path, later);
        }
        Ok(found)
    }

    /// Empties the store and the records of reads and lookups.
    pub fn reset() {
        FILES.with(|f| f.borrow_mut().clear());
        READS.with(|r| r.borrow_mut().clear());
        LOOKUPS.with(|l| l.borrow_mut().clear());
        GROWN.with(|g| g.borrow_mut().clear());
        HANDED.with(|h| h.set(0));
        ANSWERED.with(|o| o.borrow_mut().clear());
    }

    /// `path` answers a lookup as a directory.
    pub fn put_dir(path: &[u8]) {
        ANSWERED.with(|o| o.borrow_mut().insert(path.to_vec(), Ok(Some((0, true)))));
    }

    /// A lookup of `path` fails, as a vfs that does not answer.
    pub fn fail_lookup(path: &[u8]) {
        ANSWERED.with(|o| o.borrow_mut().insert(path.to_vec(), Err("vfs stat failed")));
    }

    /// The file at `path` becomes `later` just after its next lookup, as a
    /// file written between the stat and the read of a load.
    pub fn grow_after_lookup(path: &[u8], later: Vec<u8>) {
        GROWN.with(|g| g.borrow_mut().insert(path.to_vec(), later));
    }

    /// Every path looked up since the last reset.
    #[must_use]
    pub fn lookups() -> Vec<Vec<u8>> {
        LOOKUPS.with(|l| l.borrow().clone())
    }

    /// The bytes every read handed back since the last reset.
    #[must_use]
    pub fn bytes_read() -> u64 {
        HANDED.with(Cell::get)
    }

    pub fn put(path: &[u8], data: Vec<u8>) {
        FILES.with(|f| f.borrow_mut().insert(path.to_vec(), data));
    }

    pub fn reads() -> Vec<ReadCall> {
        READS.with(|r| r.borrow().clone())
    }
}
