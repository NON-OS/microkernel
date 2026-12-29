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

//! A disk for Files to write to on the host, kept as the vfs store keeps
//! one: each entry costs its bytes and one more against the room left, a
//! copy is made whole or not at all, a rename replaces a file, and a write
//! that fails leaves no file (the client's `write_new`). One tree may be
//! served read only, as the tools partition is, and one may be a second
//! drive with no room left: a move into it from elsewhere needs room there,
//! as a move from one drive to another does.

use std::collections::{BTreeMap, BTreeSet};

use files_screen_proofs::fm::disk::{Disk, Said};
use files_screen_proofs::fm::full_words::DRIVE_REMOVED;
use nonos_app_skeleton::clients::vfs::{KeptAs, NO_SPACE, READ_ONLY};

/// A file's bytes, or `None` for a folder.
pub type Kept = Option<Vec<u8>>;

pub struct FakeDisk {
    pub entries: BTreeMap<String, Kept>,
    pub modes: BTreeMap<String, u16>,
    pub room: usize,
    pub read_only: Option<&'static str>,
    /// A second drive, holding this tree, with no room left.
    pub full: Option<&'static str>,
    /// A drive pulled out, which held this tree: nothing on it answers.
    pub pulled: Option<&'static str>,
    /// The copies the disk keeps through a power off, by path.
    pub records: BTreeMap<String, Vec<u8>>,
    /// The bytes the kept copies may still grow by.
    pub record_room: usize,
    /// Files another program made, which only it may keep, as the store says.
    pub theirs: BTreeSet<String>,
}

fn cost(kept: &Kept) -> usize {
    1 + kept.as_ref().map_or(0, Vec::len)
}

fn text(path: &[u8]) -> String {
    String::from_utf8(path.to_vec()).unwrap()
}

fn within(path: &str, root: &str) -> bool {
    path == root || path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/'))
}

impl FakeDisk {
    pub fn new(room: usize) -> Self {
        FakeDisk {
            entries: BTreeMap::new(),
            modes: BTreeMap::new(),
            room,
            read_only: None,
            full: None,
            pulled: None,
            records: BTreeMap::new(),
            record_room: usize::MAX,
            theirs: BTreeSet::new(),
        }
    }

    /// `path` holding `data`, made by another program.
    pub fn theirs(mut self, path: &str, data: &[u8]) -> Self {
        self.theirs.insert(path.into());
        self.with(path, data)
    }

    /// A power off and the next start: only what the disk keeps is there,
    /// in the folders above it, and no program made it on this start.
    pub fn power_off_and_start(&mut self) {
        self.entries.clear();
        for (path, bytes) in &self.records {
            let mut at = 0;
            while let Some(i) = path[at + 1..].find('/') {
                at += 1 + i;
                self.entries.insert(path[..at].into(), None);
            }
            self.entries.insert(path.clone(), Some(bytes.clone()));
        }
        self.theirs = self.records.keys().cloned().collect();
    }

    /// `path` holding `data`, made without spending room.
    pub fn with(mut self, path: &str, data: &[u8]) -> Self {
        self.entries.insert(path.into(), Some(data.to_vec()));
        self
    }

    pub fn folder(mut self, path: &str) -> Self {
        self.entries.insert(path.into(), None);
        self
    }

    pub fn serving_read_only(mut self, root: &'static str) -> Self {
        self.read_only = Some(root);
        self
    }

    pub fn with_full_drive(mut self, root: &'static str) -> Self {
        self.full = Some(root);
        self
    }

    pub fn with_pulled_drive(mut self, root: &'static str) -> Self {
        self.pulled = Some(root);
        self
    }

    fn on_full(&self, path: &str) -> bool {
        self.full.is_some_and(|root| within(path, root))
    }

    pub fn bytes(&self, path: &str) -> Option<&[u8]> {
        self.entries.get(path)?.as_deref()
    }

    pub fn has(&self, path: &str) -> bool {
        self.entries.contains_key(path)
    }

    fn refuses(&self, path: &str) -> Said {
        if self.pulled.is_some_and(|root| within(path, root)) {
            return Err(DRIVE_REMOVED);
        }
        match self.read_only {
            Some(root) if within(path, root) => Err(READ_ONLY),
            _ => Ok(()),
        }
    }

    /// `path` and every entry inside it.
    fn tree(&self, path: &str) -> Vec<(String, Kept)> {
        let at = |(name, kept): (&String, &Kept)| (name.clone(), kept.clone());
        self.entries.iter().filter(|(n, _)| within(n, path)).map(at).collect()
    }

    fn spend(&mut self, made: &[(String, Kept)]) -> Said {
        let need: usize = made.iter().map(|(_, k)| cost(k)).sum();
        if need > self.room || made.iter().any(|(name, _)| self.on_full(name)) {
            return Err(NO_SPACE);
        }
        self.room -= need;
        self.entries.extend(made.iter().cloned());
        Ok(())
    }

    fn drop_tree(&mut self, path: &str) {
        for (name, kept) in self.tree(path) {
            self.room += cost(&kept);
            self.entries.remove(&name);
        }
    }
}

impl Disk for FakeDisk {
    fn write_new(&mut self, path: &[u8], data: &[u8]) -> Result<bool, &'static str> {
        let path = text(path);
        self.refuses(&path)?;
        if self.has(&path) {
            return Ok(false);
        }
        self.spend(&[(path, Some(data.to_vec()))]).map(|()| true)
    }

    fn mkdir_one(&mut self, path: &[u8]) -> Said {
        let path = text(path);
        self.refuses(&path)?;
        if self.has(&path) {
            return Err("already exists");
        }
        self.spend(&[(path, None)])
    }

    fn rename(&mut self, old: &[u8], new: &[u8]) -> Said {
        let (old, new) = (text(old), text(new));
        self.refuses(&old)?;
        self.refuses(&new)?;
        if !self.has(&old) {
            return Err("not found");
        }
        if self.on_full(&new) && !self.on_full(&old) {
            return Err(NO_SPACE);
        }
        self.drop_tree(&new);
        self.theirs.remove(&new);
        if self.theirs.remove(&old) {
            self.theirs.insert(new.clone());
        }
        for (name, kept) in self.tree(&old) {
            self.entries.remove(&name);
            self.entries.insert(format!("{new}{}", &name[old.len()..]), kept);
        }
        Ok(())
    }

    fn copy(&mut self, src: &[u8], dst: &[u8], recursive: bool) -> Said {
        let (src, dst) = (text(src), text(dst));
        if self.pulled.is_some_and(|root| within(&src, root)) {
            return Err(DRIVE_REMOVED);
        }
        self.refuses(&dst)?;
        if self.has(&dst) {
            return Err("already exists");
        }
        let mut made: Vec<(String, Kept)> = self.tree(&src);
        if !recursive {
            made.retain(|(name, _)| *name == src);
        }
        if made.is_empty() {
            return Err("not found");
        }
        let made: Vec<_> =
            made.into_iter().map(|(n, k)| (format!("{dst}{}", &n[src.len()..]), k)).collect();
        self.spend(&made)
    }

    fn unlink(&mut self, path: &[u8]) -> Said {
        let path = text(path);
        self.refuses(&path)?;
        match self.entries.get(&path) {
            Some(Some(_)) => {
                self.drop_tree(&path);
                Ok(())
            }
            Some(None) => Err("is a directory"),
            None => Err("not found"),
        }
    }

    fn rmdir(&mut self, path: &[u8], _recursive: bool) -> Said {
        let path = text(path);
        self.refuses(&path)?;
        match self.entries.get(&path) {
            Some(None) => {
                self.drop_tree(&path);
                Ok(())
            }
            Some(Some(_)) => Err("not a directory"),
            None => Err("not found"),
        }
    }

    fn chmod(&mut self, path: &[u8], mode: u16) -> Said {
        let path = text(path);
        self.refuses(&path)?;
        if !self.has(&path) {
            return Err("not found");
        }
        self.modes.insert(path, mode);
        Ok(())
    }

    fn keep(&mut self, path: &[u8]) -> Said {
        let path = text(path);
        let Some(Some(bytes)) = self.entries.get(&path) else {
            return Err("not found");
        };
        if self.theirs.contains(&path) {
            return Err("access denied");
        }
        let before = self.records.get(&path).map_or(0, Vec::len);
        if bytes.len().saturating_sub(before) > self.record_room {
            return Err(NO_SPACE);
        }
        self.record_room -= bytes.len().saturating_sub(before);
        self.records.insert(path, bytes.clone());
        Ok(())
    }

    fn forget(&mut self, path: &[u8]) -> Said {
        let path = text(path);
        if !self.has(&path) {
            return Err("not found");
        }
        if self.theirs.contains(&path) {
            return Err("access denied");
        }
        self.records.remove(&path);
        Ok(())
    }

    fn files_below(&mut self, dir: &[u8]) -> Result<Vec<Vec<u8>>, &'static str> {
        let dir = text(dir);
        let below =
            self.entries.iter().filter(|(p, k)| k.is_some() && within(p, &dir) && **p != dir);
        Ok(below.map(|(p, _)| p.clone().into_bytes()).collect())
    }

    fn kept_in(&mut self, dir: &[u8]) -> Result<Vec<(Vec<u8>, KeptAs)>, &'static str> {
        let dir = text(dir);
        let mut out = Vec::new();
        for (path, kept) in &self.records {
            let Some(name) = path.strip_prefix(&dir).and_then(|r| r.strip_prefix('/')) else {
                continue;
            };
            if name.contains('/') {
                continue;
            }
            let Some(Some(now)) = self.entries.get(path) else {
                continue;
            };
            let how = if now == kept { KeptAs::Same } else { KeptAs::Older };
            out.push((name.as_bytes().to_vec(), how));
        }
        Ok(out)
    }
}
