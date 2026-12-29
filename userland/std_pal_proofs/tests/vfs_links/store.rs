// NONOS Operating System (AGPL-3.0-or-later)
//! The link store of the file service as shipped, over a table of files
//! that stands in for the rest of the store: /tmp and /etc directories, a
//! directory /tmp/d and a file /tmp/f.

use std::cell::Cell;

#[path = "../../../capsule_vfs/src/store/fdtable/caller_root.rs"]
mod caller_root;
#[path = "../../../capsule_vfs/src/store/fdtable/links.rs"]
pub mod links;
#[path = "../../../capsule_vfs/src/store/fdtable/rooted/mod.rs"]
mod rooted;

#[path = "../../../capsule_vfs/src/store/toolchains.rs"]
pub mod toolchains;

#[path = "../../../capsule_vfs/src/store/owned/tool_trees.rs"]
pub mod tool_trees;

pub mod owned {
    pub use super::tool_trees::{tool_tree_of, TOOL_TREES};

    // No owned tree is planted here.
    pub struct Tree {
        pub path: &'static str,
    }
    pub const OWNED: [Tree; 0] = [];
}

pub mod guarded {
    pub const GUARDED: [&str; 0] = [];
}

pub use caller_root::{CallerRoot, OneRoot};

// Only the refusals links.rs gives; store_error.rs holds the rest.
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

mod types {
    pub use super::StoreError;

    pub type StoreResult<T> = Result<T, StoreError>;

    pub struct File {
        pub name: String,
        pub is_dir: bool,
    }

    pub struct Store {
        pub(super) files: Vec<File>,
        pub(super) links: super::links::Links,
        pub(super) link_swept: Option<i64>,
    }

    impl Store {
        pub(super) fn find(&self, name: &str) -> Option<usize> {
            self.files.iter().position(|f| f.name == name)
        }

        // store/fdtable/mkdir.rs parent_ready over a table with every
        // directory stored.
        pub(super) fn parent_ready(&self, path: &str) -> StoreResult<()> {
            let parent = path.rfind('/').map_or("", |i| &path[..i]);
            match self.find(parent) {
                Some(i) if self.files[i].is_dir => Ok(()),
                Some(_) => Err(StoreError::NotDir),
                None => Err(StoreError::NotFound),
            }
        }
    }
}

pub use types::Store;

impl Store {
    pub fn seeded() -> Store {
        let file = |name: &str, is_dir| types::File { name: name.into(), is_dir };
        let files = vec![
            file("/tmp", true),
            file("/etc", true),
            file("/tmp/d", true),
            file("/tmp/f", false),
        ];
        Store { files, links: Default::default(), link_swept: None }
    }

    pub fn plant(&mut self, name: &str, is_dir: bool) {
        self.files.push(types::File { name: name.into(), is_dir });
    }
}

mod time {
    pub fn now_ms() -> u64 {
        1
    }
}

// Every maker lives here, so no sweep drops a link. The clock stands at 1,
// so a store sweeps once and never again: no test here may count on a
// second sweep.
mod liveness {
    pub fn uptime_ms() -> i64 {
        1
    }

    pub fn pid_alive(_: u32) -> bool {
        true
    }
}

mod ino {
    thread_local!(static NEXT: super::Cell<u64> = const { super::Cell::new(100) });

    pub fn next() -> u64 {
        NEXT.with(|n| n.replace(n.get() + 1))
    }
}
