// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A disk of the tests: files in memory, what reached the disk apart from
//! what is only written, and one step that fails when asked; a write that
//! fails leaves half its bytes.

use std::collections::{BTreeMap, BTreeSet};

use crate::reviews_disk::{Disk, Done};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Write,
    Rename,
    Persist,
}

#[derive(Default)]
pub struct Fake {
    files: BTreeMap<Vec<u8>, Vec<u8>>,
    /// What a crash now would leave: each path as it last reached the disk.
    kept: BTreeMap<Vec<u8>, Vec<u8>>,
    persisted: BTreeSet<Vec<u8>>,
    pub fail: Option<Step>,
    /// The disk cannot say whether a file is there.
    pub blind: bool,
}

impl Fake {
    pub fn with(path: &[u8], data: &[u8]) -> Self {
        let mut d = Self::default();
        d.files.insert(path.to_vec(), data.to_vec());
        d.kept.insert(path.to_vec(), data.to_vec());
        d.persisted.insert(path.to_vec());
        d
    }

    pub fn file(&self, path: &[u8]) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }

    pub fn durable(&self, path: &[u8]) -> bool {
        self.persisted.contains(path) && self.kept.get(path) == self.files.get(path)
    }

    fn fails(&self, step: Step) -> Done {
        if self.fail == Some(step) {
            return Err("the disk failed");
        }
        Ok(())
    }
}

impl Disk for Fake {
    fn mkdir(&mut self, _path: &[u8]) -> Done {
        Ok(())
    }
    fn unlink(&mut self, path: &[u8]) -> Done {
        self.files.remove(path);
        self.kept.remove(path);
        self.persisted.remove(path);
        Ok(())
    }
    fn write_file(&mut self, path: &[u8], data: &[u8]) -> Done {
        if self.fail == Some(Step::Write) {
            // A torn write: half the bytes land, then the disk fails.
            self.files.insert(path.to_vec(), data[..data.len() / 2].to_vec());
            return Err("the disk failed");
        }
        self.files.insert(path.to_vec(), data.to_vec());
        Ok(())
    }
    fn rename(&mut self, from: &[u8], to: &[u8]) -> Done {
        self.fails(Step::Rename)?;
        let data = self.files.remove(from).ok_or("no such file")?;
        self.files.insert(to.to_vec(), data);
        self.persisted.remove(to);
        Ok(())
    }
    fn persist(&mut self, path: &[u8]) -> Done {
        self.fails(Step::Persist)?;
        let data = self.files.get(path).ok_or("no such file")?.clone();
        self.kept.insert(path.to_vec(), data);
        self.persisted.insert(path.to_vec());
        Ok(())
    }
    fn exists(&mut self, path: &[u8]) -> Result<bool, &'static str> {
        if self.blind {
            return Err("the disk cannot say");
        }
        Ok(self.files.contains_key(path))
    }
    fn read_file(&mut self, path: &[u8], cap: u32) -> Result<Vec<u8>, &'static str> {
        let data = self.files.get(path).ok_or("no such file")?;
        let cap = usize::try_from(cap).unwrap_or(usize::MAX);
        Ok(data.iter().take(cap).copied().collect())
    }
}
