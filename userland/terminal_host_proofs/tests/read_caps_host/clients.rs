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

//! Host stand-in for nonos_app_skeleton's vfs client, over an in-memory store.

#[path = "../../../app_skeleton/src/clients/vfs/errmsg.rs"]
mod vfs_errmsg;

pub mod vfs {
    // Replaces app_skeleton/src/clients/vfs. read_file keeps what the real
    // chunked loop promises: the same path check, an error when the open
    // fails (here, no file), and a file longer than max_bytes handed back
    // cut to max_bytes, Ok, since the real loop stops there. write_file,
    // mkdir, stat_full, list_paths, unlink, chmod and VfsStream answer from
    // the same store; copy and rename move a file and write down each ask.
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    pub use super::vfs_errmsg::errmsg;

    /// The call, and the two paths it was given.
    type Move = (&'static str, Vec<u8>, Vec<u8>);

    thread_local! {
        static FILES: RefCell<BTreeMap<Vec<u8>, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
        static REFUSED: RefCell<BTreeMap<Vec<u8>, i32>> = const { RefCell::new(BTreeMap::new()) };
        static DIRS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
        static UNREAD: RefCell<BTreeMap<Vec<u8>, i32>> = const { RefCell::new(BTreeMap::new()) };
        static WRITES: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
        static MOVES: RefCell<Vec<Move>> = const { RefCell::new(Vec::new()) };
    }

    pub fn read_file(_owner: u32, path: &[u8], max_bytes: u32) -> Result<Vec<u8>, &'static str> {
        if path.is_empty() || path.len() > 255 {
            return Err("vfs path invalid");
        }
        FILES.with(|f| match f.borrow().get(path) {
            Some(data) => Ok(data[..data.len().min(max_bytes as usize)].to_vec()),
            None => Err("vfs open failed"),
        })
    }

    /// Why a read failed, as the real client tells it.
    pub enum ReadFailed {
        Invalid,
        Absent,
        Late,
        Refused(i32),
        Unread(&'static str),
    }

    /// read_file, with why it failed: a path refused with its status, a
    /// path with no file absent.
    pub fn read_file_why(
        owner: u32,
        path: &[u8],
        max_bytes: u32,
        _timeout_ms: u64,
    ) -> Result<Vec<u8>, ReadFailed> {
        if let Some(status) = refused(path) {
            return Err(ReadFailed::Refused(status));
        }
        if let Some(status) = UNREAD.with(|u| u.borrow().get(path).copied()) {
            return Err(ReadFailed::Unread(super::vfs_errmsg::read_refused(status)));
        }
        read_file(owner, path, max_bytes).map_err(|why| match why {
            "vfs path invalid" => ReadFailed::Invalid,
            _ => ReadFailed::Absent,
        })
    }

    /// Makes vfs open `path` but fail its read with `status`.
    pub fn fail_read(path: &[u8], status: i32) {
        UNREAD.with(|u| u.borrow_mut().insert(path.to_vec(), status));
    }

    /// Makes vfs refuse to open `path` with `status`.
    pub fn refuse(path: &[u8], status: i32) {
        REFUSED.with(|r| r.borrow_mut().insert(path.to_vec(), status));
    }

    pub fn write_file(_owner: u32, path: &[u8], data: &[u8]) -> Result<(), &'static str> {
        WRITES.with(|w| w.borrow_mut().push(path.to_vec()));
        put(path, data.to_vec());
        Ok(())
    }

    /// A path's size and whether it is a directory, as find's -type asks.
    pub fn stat(owner: u32, path: &[u8]) -> Result<(u64, bool), &'static str> {
        stat_full(owner, path).map(|(size, dir, ..)| (size, dir))
    }

    pub fn mkdir(_owner: u32, _path: &[u8]) -> Result<(), &'static str> {
        Ok(())
    }

    pub fn stat_full(_owner: u32, path: &[u8]) -> Result<(u64, bool, u64, bool), &'static str> {
        if DIRS.with(|d| d.borrow().iter().any(|p| p == path)) {
            return Ok((0, true, 0, false));
        }
        FILES.with(|f| match f.borrow().get(path) {
            Some(data) => Ok((data.len() as u64, false, 0, false)),
            None => Err("vfs stat failed"),
        })
    }

    /// list_paths_why, a refusal told as the real client tells it.
    pub fn list_paths(owner: u32, prefix: &[u8]) -> Result<Vec<String>, &'static str> {
        list_paths_why(owner, prefix).map_err(|e| match e {
            ListFail::Status(_) => "vfs list failed",
            ListFail::Local(why) => why,
        })
    }

    /// Why a listing failed, as the real client tells it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ListFail {
        Status(i32),
        Local(&'static str),
    }

    /// Every path under `prefix`, a directory's with a `/` after it; a
    /// prefix the store refuses with its status. As the real client, a
    /// name that is not UTF-8 makes the whole listing malformed.
    pub fn list_paths_why(_owner: u32, prefix: &[u8]) -> Result<Vec<String>, ListFail> {
        if prefix.len() > 255 {
            return Err(ListFail::Local("vfs path invalid"));
        }
        if let Some(status) = refused(prefix) {
            return Err(ListFail::Status(status));
        }
        let mut under: Vec<Vec<u8>> = FILES.with(|f| f.borrow().keys().cloned().collect());
        under.extend(
            DIRS.with(|d| d.borrow().iter().map(|p| [p, &b"/"[..]].concat()).collect::<Vec<_>>()),
        );
        under.retain(|p| p.starts_with(prefix) && p.len() > prefix.len());
        under.sort();
        under
            .into_iter()
            .map(|p| String::from_utf8(p).map_err(|_| ListFail::Local("vfs list malformed")))
            .collect()
    }

    /// Each copy and rename asked for, the paths as sent.
    pub fn moves() -> Vec<(&'static str, Vec<u8>, Vec<u8>)> {
        MOVES.with(|m| std::mem::take(&mut *m.borrow_mut()))
    }

    /// Copy or rename `src` to `dst`, as the real client checks each path
    /// and the store answers.
    fn moved(verb: &'static str, src: &[u8], dst: &[u8], keep: bool) -> Result<(), &'static str> {
        if src.is_empty() || src.len() > 255 || dst.is_empty() || dst.len() > 255 {
            return Err("vfs path invalid");
        }
        MOVES.with(|m| m.borrow_mut().push((verb, src.to_vec(), dst.to_vec())));
        if let Some(status) = refused(src).or_else(|| refused(dst)) {
            return Err(errmsg(status));
        }
        let data = FILES.with(|f| f.borrow().get(src).cloned()).ok_or(errmsg(-2))?;
        if !keep {
            FILES.with(|f| f.borrow_mut().remove(src));
        }
        put(dst, data);
        Ok(())
    }

    pub fn copy(_owner: u32, src: &[u8], dst: &[u8], _recursive: bool) -> Result<(), &'static str> {
        moved("copy", src, dst, true)
    }

    pub fn rename(_owner: u32, src: &[u8], dst: &[u8]) -> Result<(), &'static str> {
        moved("rename", src, dst, false)
    }

    pub fn unlink(_owner: u32, path: &[u8]) -> Result<(), &'static str> {
        if let Some(status) = refused(path) {
            return Err(errmsg(status));
        }
        FILES.with(|f| f.borrow_mut().remove(path)).map(|_| ()).ok_or(errmsg(-2))
    }

    /// A directory goes when it holds nothing, or with all it holds when
    /// `recursive`; else vfs says it is not empty.
    pub fn rmdir(_owner: u32, path: &[u8], recursive: bool) -> Result<(), &'static str> {
        if let Some(status) = refused(path) {
            return Err(errmsg(status));
        }
        let mut under = path.to_vec();
        under.push(b'/');
        let held = FILES.with(|f| f.borrow().keys().any(|k| k.starts_with(&under)));
        if held && !recursive {
            return Err(errmsg(-39));
        }
        FILES.with(|f| f.borrow_mut().retain(|k, _| !k.starts_with(&under)));
        DIRS.with(|d| d.borrow_mut().retain(|p| p != path));
        Ok(())
    }

    /// What a stat finds at `path`: its size and whether it is a directory,
    /// None when nothing is there, or the message of the status it was
    /// refused with.
    pub fn lookup(_owner: u32, path: &[u8]) -> Result<Option<(u64, bool)>, &'static str> {
        if path.is_empty() || path.len() > 255 {
            return Err("vfs path invalid");
        }
        if let Some(status) = refused(path) {
            return Err(errmsg(status));
        }
        if DIRS.with(|d| d.borrow().iter().any(|p| p == path)) {
            return Ok(Some((0, true)));
        }
        Ok(FILES.with(|f| f.borrow().get(path).map(|d| (d.len() as u64, false))))
    }

    fn refused(path: &[u8]) -> Option<i32> {
        REFUSED.with(|r| r.borrow().get(path).copied())
    }

    /// Puts a directory at `path`.
    pub fn put_dir(path: &[u8]) {
        DIRS.with(|d| d.borrow_mut().push(path.to_vec()));
    }

    /// Whether anything is at `path`.
    pub fn holds(path: &[u8]) -> bool {
        DIRS.with(|d| d.borrow().iter().any(|p| p == path))
            || FILES.with(|f| f.borrow().contains_key(path))
    }

    pub fn chmod(_owner: u32, path: &[u8], _mode: u16) -> Result<(), &'static str> {
        stat_full(_owner, path).map(|_| ())
    }

    /// An open file read by window, as the real stream reads it in chunks.
    pub struct VfsStream {
        data: Vec<u8>,
    }

    impl VfsStream {
        pub fn open(_owner: u32, path: &[u8]) -> Result<VfsStream, &'static str> {
            FILES
                .with(|f| f.borrow().get(path).cloned())
                .map(|data| VfsStream { data })
                .ok_or("vfs open failed")
        }

        pub fn read_window(&mut self, offset: u64, len: u32) -> Result<Vec<u8>, &'static str> {
            let at = usize::try_from(offset).map_err(|_| "vfs offset")?.min(self.data.len());
            let end = at.saturating_add(len as usize).min(self.data.len());
            Ok(self.data[at..end].to_vec())
        }
    }

    /// Puts `data` at `path`, as a file already on the volume.
    pub fn put(path: &[u8], data: Vec<u8>) {
        FILES.with(|f| f.borrow_mut().insert(path.to_vec(), data));
    }

    /// The paths written, in order.
    pub fn writes() -> Vec<Vec<u8>> {
        WRITES.with(|w| w.borrow().clone())
    }
}
