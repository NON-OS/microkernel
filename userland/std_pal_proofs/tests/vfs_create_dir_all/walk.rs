// NONOS Operating System (AGPL-3.0-or-later)
//! The walk of std (`library/std/src/fs.rs`, `DirBuilder::create_dir_all`)
//! as it stands, over `DirBuilder::mkdir` of nonos-std
//! (`sys/fs/nonos/dir.rs`) and the stat of `stat.rs`.

use crate::store::STORE;
use crate::sys::fs::nonos::transport::file_root;
use crate::{root_dir, stat};
use std::io::{self, ErrorKind};
use std::path::Path;

/// `DirBuilder::mkdir` of nonos-std: the service asked, then `root_dir.rs`.
pub fn mkdir(p: &Path) -> io::Result<()> {
    let asked = STORE.with(|s| s.borrow_mut().mkdir(p.to_str().expect("a path")));
    root_dir::made(p, asked, file_root)
}

pub fn is_dir(p: &Path) -> bool {
    stat::stat(p).is_ok_and(|a| a.1)
}

/// `DirBuilder::create_dir_all` of std, as it stands.
pub fn create_dir_all(path: &Path) -> io::Result<()> {
    if path == Path::new("") || path.parent().is_none() {
        return Ok(());
    }
    let ancestors = path.ancestors();
    let mut uncreated_dirs = 0;
    for ancestor in ancestors {
        if ancestor == Path::new("") || ancestor.parent().is_none() {
            break;
        }
        match mkdir(ancestor) {
            Ok(()) => break,
            Err(e) if e.kind() == ErrorKind::NotFound => uncreated_dirs += 1,
            Err(e) if e.kind() == ErrorKind::AlreadyExists && is_dir(ancestor) => break,
            Err(e) => return Err(e),
        }
    }
    let mut uncreated_dirs_vec = Vec::with_capacity(uncreated_dirs);
    uncreated_dirs_vec.extend(ancestors.take(uncreated_dirs));
    for uncreated_dir in uncreated_dirs_vec.iter().rev() {
        if let Err(e) = mkdir(uncreated_dir) {
            if e.kind() != ErrorKind::AlreadyExists || !is_dir(uncreated_dir) {
                return Err(e);
            }
        }
    }
    Ok(())
}
