// NONOS Operating System (AGPL-3.0-or-later)
//! The file service as canonicalize meets it: links followed for their
//! maker alone (EACCES for others), readlink EINVAL at a file or directory,
//! and a rooted caller held inside its root and refused readlink outright
//! (`capsule_vfs` `server/fs_gate/rooted_ops.rs`), with a stat that does not
//! follow to say what stands there. Every request is logged.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

pub const ME: u32 = 31;

#[derive(Clone)]
pub enum Node {
    Dir,
    File,
    Link(&'static str, u32),
}

#[derive(Default)]
pub struct Model {
    pub nodes: BTreeMap<PathBuf, Node>,
    pub root: Option<&'static str>,
    // A server that admitted readlink to a rooted caller.
    pub rooted_readlink: bool,
    pub cwd: &'static str,
    pub calls: Vec<(char, PathBuf)>,
}

thread_local!(pub static MODEL: RefCell<Model> = RefCell::new(Model::default()));

pub fn with<T>(f: impl FnOnce(&mut Model) -> T) -> T {
    MODEL.with(|m| f(&mut m.borrow_mut()))
}

pub fn plant(nodes: &[(&str, Node)]) {
    with(|m| m.nodes.extend(nodes.iter().map(|(p, n)| (PathBuf::from(p), n.clone()))));
}

impl Model {
    fn outside_root(&self, p: &Path) -> bool {
        self.root.is_some_and(|r| !p.starts_with(r))
    }

    pub fn readlink(&mut self, p: &Path) -> Result<PathBuf> {
        self.calls.push(('r', p.to_path_buf()));
        if self.root.is_some() && (!self.rooted_readlink || self.outside_root(p)) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        // The walk asks only of a path whose every directory it has read.
        for dir in p.ancestors().skip(1) {
            let is_dir = dir == Path::new("/") || matches!(self.nodes.get(dir), Some(Node::Dir));
            assert!(is_dir, "readlink of {p:?} through {dir:?}");
        }
        match self.nodes.get(p) {
            Some(Node::Link(to, ME)) => Ok(PathBuf::from(to)),
            Some(Node::Link(..)) => Err(ErrorKind::PermissionDenied.into()),
            Some(_) => Err(ErrorKind::InvalidInput.into()),
            None => Err(ErrorKind::NotFound.into()),
        }
    }

    // A stat that does not follow: whether `p` is a link, of any maker, as a
    // root that holds its stamp is answered; refused outside the root.
    pub fn lstat(&mut self, p: &Path) -> Result<bool> {
        self.calls.push(('l', p.to_path_buf()));
        if self.outside_root(p) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        match self.nodes.get(p) {
            Some(Node::Link(..)) => Ok(true),
            Some(_) => Ok(false),
            None => Err(ErrorKind::NotFound.into()),
        }
    }
}
