// NONOS Operating System (AGPL-3.0-or-later)
//! canonicalize of nonos-std over the link store as shipped (ADR 0006, the
//! L2 row of the links tests page): the tool at the run root `R` asks each
//! prefix of readlink and of a stat that does not follow, both ruled at
//! the last component as the walk of the file service rules them
//! (link_rules.rs), and a link of its child `C` leads it to no path of the
//! pack in `R/tool`.

#![feature(io_error_more)]

extern crate alloc;

use std::cell::RefCell;
use std::io::{self, ErrorKind};
use std::path::{self, Path, PathBuf};
use std::{ffi, str, vec};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/canon_walk.rs"]
pub mod canon_walk;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/canonicalize.rs"]
pub mod canonicalize;
#[path = "../../capsule_vfs/src/server/link_rules.rs"]
pub mod link_rules;
#[path = "vfs_links/store.rs"]
pub mod store;
#[path = "vfs_canon_store/sys.rs"]
pub mod sys;

#[path = "../../capsule_vfs/src/protocol/errno.rs"]
pub mod errno;
#[path = "../../capsule_vfs/src/protocol/types.rs"]
pub mod types;

pub mod protocol {
    pub use super::{errno::*, types::*};
}

use protocol::{OP_READLINK, OP_STAT};
use store::{CallerRoot, OneRoot, Store};

pub const R: &str = "/tmp/rustc/00000000000000aa.1";
const C: &str = "/tmp/rustc/00000000000000aa.1/child/1";
const TOOL: u32 = 9;

thread_local!(static STORE: RefCell<Store> = RefCell::new(Store::seeded()));

fn rooted(root: &str) -> CallerRoot {
    CallerRoot::Rooted(root.into())
}

/// Whether the walk of the file service refuses `op` at the last
/// component `p` to the tool, under its one root.
fn refused(s: &Store, op: u16, p: &Path) -> bool {
    let ask = || rooted(R);
    link_rules::refused_use(s, op, &p.to_string_lossy(), TOOL, &OneRoot::new(&ask))
}

mod links {
    use super::{refused, rooted, ErrorKind, Path, PathBuf, OP_READLINK, R, STORE, TOOL};

    pub fn readlink(p: &Path) -> std::io::Result<PathBuf> {
        STORE.with(|s| {
            let s = s.borrow();
            if refused(&s, OP_READLINK, p) {
                return Err(ErrorKind::PermissionDenied.into());
            }
            match s.read_link(&p.to_string_lossy(), TOOL, &rooted(R)) {
                Ok(text) => Ok(PathBuf::from(text)),
                Err(_) if s.link_at(&p.to_string_lossy()).is_some() => {
                    Err(ErrorKind::PermissionDenied.into())
                }
                Err(_) => Err(ErrorKind::InvalidInput.into()),
            }
        })
    }
}

/// A stat that does not follow: a link the tool may look at, or anything
/// else, which the walk refuses nothing.
pub fn lstat(p: &Path) -> io::Result<bool> {
    STORE.with(|s| {
        let s = s.borrow();
        if refused(&s, OP_STAT, p) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        Ok(s.link_at(&p.to_string_lossy()).is_some())
    })
}

fn plant() {
    STORE.with(|s| {
        let mut s = s.borrow_mut();
        let dirs = ["/tmp/rustc", R, &format!("{R}/child"), C, &format!("{R}/tool")];
        let more = [
            &format!("{R}/tool/src"),
            &format!("{C}/d"),
            &format!("{C}/d/e"),
            &format!("{C}/d/e/f"),
        ];
        dirs.into_iter().chain(more.iter().map(|d| d.as_str())).for_each(|d| s.plant(d, true));
        s.plant(&format!("{R}/tool/src/lib.rs"), false);
        s.plant(&format!("{R}/tool/x"), false);
        let links =
            [("m", "d/e/f", C), ("d/e/f/l", "../../../tool/x", C), ("src", "../../tool/src", R)];
        for (at, target, stamp) in links.into_iter().chain([("out", "src", C)]) {
            let maker = if stamp == R { TOOL } else { 8 };
            s.make_link(&format!("{C}/{at}"), target, maker, &rooted(stamp)).expect(at);
        }
    });
}

#[test]
fn a_link_of_the_child_leads_the_tool_to_no_path_of_its_pack() {
    plant();
    for path in [format!("{C}/m/l"), format!("{C}/out/lib.rs")] {
        let got = canonicalize::canonicalize(Path::new(&path));
        assert_eq!(
            got.as_ref().map_err(io::Error::kind),
            Err(ErrorKind::PermissionDenied),
            "{path}"
        );
    }
    let own = canonicalize::canonicalize(Path::new(&format!("{C}/src/lib.rs")));
    assert_eq!(own.ok(), Some(PathBuf::from(format!("{R}/tool/src/lib.rs"))), "its own link");
}
