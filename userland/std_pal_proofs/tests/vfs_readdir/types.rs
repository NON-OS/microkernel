// NONOS Operating System (AGPL-3.0-or-later)
//! The table of files and the refusals that stand in for the rest of the
//! store under the listing store of vfs_readdir.

use super::StoreError as E;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    NotFound,
    Full,
    AccessDenied,
    Exists,
    NotDir,
    Inval,
    NotPermitted,
    NameTooLong,
}

pub type StoreResult<T> = Result<T, StoreError>;
type Stat = Result<(u64, bool, u64, u16), StoreError>;

pub struct File {
    pub name: String,
    pub data: Vec<u8>,
    pub is_dir: bool,
    pub mtime: u64,
    pub mode: u16,
    pub owner: u32,
}

// The package drive and the bundles shelf, neither present.
pub struct Absent;

impl Absent {
    pub fn present(&self) -> bool {
        false
    }
    pub fn stat(&self, _: &str) -> Stat {
        Err(E::NotFound)
    }
    pub fn list(&self, _: &str, _: usize) -> Vec<u8> {
        Vec::new()
    }
    pub fn children(&self, _: &str, _: usize, _: Option<&str>) -> Vec<u8> {
        Vec::new()
    }
    pub fn each_below(&self, _: &str, _: impl FnMut(&str, bool)) {}
}

pub struct Store {
    pub files: Vec<File>,
    pub(super) links: super::links::Links,
    pub(super) link_swept: Option<i64>,
    pub pkg: Absent,
    pub bundles: Absent,
}

impl Store {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.files.iter().position(|f| f.name == name)
    }

    pub fn size_of(&self, i: usize) -> u64 {
        self.files.get(i).map_or(0, |f| f.data.len() as u64)
    }

    // mkdir.rs parent_ready, over a table with every directory stored.
    pub fn parent_ready(&self, path: &str) -> StoreResult<()> {
        let parent = path.rfind('/').map_or("", |i| &path[..i]);
        match self.find(parent) {
            Some(i) if self.files[i].is_dir => Ok(()),
            Some(_) => Err(E::NotDir),
            None => Err(E::NotFound),
        }
    }
}
