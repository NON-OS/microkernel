// NONOS Operating System (AGPL-3.0-or-later)
//! The listing store of the file service as shipped over a small table of
//! files, with no package drive, bundles or guarded tree.

#[path = "../../../capsule_vfs/src/store/fdtable/caller_root.rs"]
mod caller_root;
#[path = "../../../capsule_vfs/src/store/fdtable/children.rs"]
mod children;
#[path = "../../../capsule_vfs/src/store/fdtable/dirstat.rs"]
mod dirstat;
#[path = "../../../capsule_vfs/src/store/fdtable/links.rs"]
pub mod links;
#[path = "../../../capsule_vfs/src/store/fdtable/query.rs"]
mod query;
#[path = "../../../capsule_vfs/src/store/fdtable/rooted/mod.rs"]
mod rooted;
#[path = "../../../capsule_vfs/src/store/fdtable/shown.rs"]
mod shown;
#[path = "../../../capsule_vfs/src/store/owned/tool_trees.rs"]
pub mod tool_trees;
#[path = "../../../capsule_vfs/src/store/toolchains.rs"]
pub mod toolchains;

pub mod owned {
    pub use super::tool_trees::{tool_tree_of, TOOL_TREES};

    // No guarded or owned tree is planted here.
    pub fn hidden(_: &str) -> bool {
        false
    }

    pub struct Tree {
        pub path: &'static str,
    }
    pub const OWNED: [Tree; 0] = [];
}

pub mod guarded {
    pub const GUARDED: [&str; 0] = [];
}

pub use caller_root::{CallerRoot, OneRoot};
pub use types::{Store, StoreError};

#[path = "types.rs"]
pub mod types;

impl Store {
    pub fn seeded() -> Store {
        let file = |name: &str, is_dir| {
            let (name, data, mtime, mode, owner) = (name.into(), Vec::new(), 1, 0o644, 31);
            types::File { name, data, is_dir, mtime, mode, owner }
        };
        let files = vec![file("/tmp", true), file("/tmp/d", true), file("/tmp/f", false)];
        let (pkg, bundles, link_swept) = (types::Absent, types::Absent, None);
        Store { files, links: Default::default(), link_swept, pkg, bundles }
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
    pub fn next() -> u64 {
        100
    }
}
