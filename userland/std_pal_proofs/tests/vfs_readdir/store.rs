// NONOS Operating System (AGPL-3.0-or-later)
//! The listing store of the file service as shipped over a small table of
//! files, with no package drive, bundles or guarded tree.

#[path = "../../../capsule_vfs/src/store/fdtable/children.rs"]
mod children;
#[path = "../../../capsule_vfs/src/store/fdtable/dirstat.rs"]
mod dirstat;
#[path = "../../../capsule_vfs/src/store/fdtable/links.rs"]
pub mod links;
#[path = "../../../capsule_vfs/src/store/fdtable/query.rs"]
mod query;
#[path = "../../../capsule_vfs/src/store/fdtable/shown.rs"]
mod shown;
#[path = "../../../capsule_vfs/src/store/owned/tool_trees.rs"]
pub mod tool_trees;
#[path = "../../../capsule_vfs/src/store/toolchains.rs"]
pub mod toolchains;

pub mod owned {
    pub use super::tool_trees::tool_tree_of;

    // No guarded or owned tree is planted here.
    pub fn hidden(_: &str) -> bool {
        false
    }
}

pub use types::{Store, StoreError};

pub mod types {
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
        pub(super) links: Vec<super::links::Link>,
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
}

impl Store {
    pub fn seeded() -> Store {
        let file = |name: &str, is_dir| {
            let (name, data, mtime, mode, owner) = (name.into(), Vec::new(), 1, 0o644, 31);
            types::File { name, data, is_dir, mtime, mode, owner }
        };
        let files = vec![file("/tmp", true), file("/tmp/d", true), file("/tmp/f", false)];
        Store { files, links: Vec::new(), pkg: types::Absent, bundles: types::Absent }
    }
}

mod time {
    pub fn now_ms() -> u64 {
        1
    }
}

mod ino {
    pub fn next() -> u64 {
        100
    }
}
