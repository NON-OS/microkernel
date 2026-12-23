// NONOS Operating System (AGPL-3.0-or-later)
//! A store of folders behind the root gate: a rooted caller is refused
//! EACCES every path outside its root, folders above it included, as
//! `capsule_vfs` `server/fs_gate/rooted.rs` refuses it.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io;

pub struct Store {
    pub dirs: BTreeSet<String>,
    pub root: Option<String>,
    // Folders whose children the store refuses to make, EACCES.
    pub sealed: BTreeSet<String>,
}

thread_local! {
    pub static STORE: RefCell<Store> = const { RefCell::new(Store {
        dirs: BTreeSet::new(), root: None, sealed: BTreeSet::new(),
    }) };
}

const EACCES: i32 = 13;
const ENOENT: i32 = 2;
const EEXIST: i32 = 17;

impl Store {
    fn gate(&self, path: &str) -> io::Result<()> {
        let inside =
            |r: &str| path.strip_prefix(r).is_some_and(|t| t.is_empty() || t.starts_with('/'));
        match &self.root {
            Some(r) if !inside(r) => Err(io::Error::from_raw_os_error(EACCES)),
            _ => Ok(()),
        }
    }

    fn parent(path: &str) -> &str {
        path.rsplit_once('/').map_or("/", |(p, _)| if p.is_empty() { "/" } else { p })
    }

    pub fn mkdir(&mut self, path: &str) -> io::Result<()> {
        self.gate(path)?;
        let parent = Self::parent(path);
        if self.sealed.contains(parent) {
            return Err(io::Error::from_raw_os_error(EACCES));
        }
        if self.dirs.contains(path) {
            return Err(io::Error::from_raw_os_error(EEXIST));
        }
        if parent != "/" && !self.dirs.contains(parent) {
            return Err(io::Error::from_raw_os_error(ENOENT));
        }
        self.dirs.insert(path.to_owned());
        Ok(())
    }

    pub fn stat(&self, path: &str) -> io::Result<()> {
        self.gate(path)?;
        if path == "/" || self.dirs.contains(path) {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(ENOENT))
        }
    }
}
