// NONOS Operating System (AGPL-3.0-or-later)
//! The file service as canonicalize meets it: links followed for their
//! maker alone (EACCES for others), readlink EINVAL at a file or directory,
//! and a rooted caller held inside its root and refused readlink outright
//! (capsule_vfs server/fs_gate/rooted_ops.rs). Every request is logged.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Result};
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

    // Follows links as link_walk.rs does, `..` in a target taking the
    // component before it.
    pub fn stat(&mut self, p: &Path) -> Result<()> {
        self.calls.push(('s', p.to_path_buf()));
        if self.outside_root(p) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        let mut left = names(p);
        let (mut at, mut hops) = (PathBuf::from("/"), 0);
        while let Some(name) = left.pop() {
            if name == ".." {
                at.pop();
                continue;
            }
            let next = at.join(&name);
            match self.nodes.get(&next) {
                Some(Node::Link(to, ME)) if hops < 40 => {
                    hops += 1;
                    if to.starts_with('/') {
                        at = PathBuf::from("/");
                    }
                    left.extend(names(Path::new(to)));
                }
                Some(Node::Link(_, ME)) => return Err(ErrorKind::FilesystemLoop.into()),
                Some(Node::Link(..)) => return Err(ErrorKind::PermissionDenied.into()),
                Some(_) => at = next,
                None => return Err(Error::from(ErrorKind::NotFound)),
            }
        }
        Ok(())
    }
}

// The components of `p` last first, so the next is popped off the end.
fn names(p: &Path) -> Vec<String> {
    let mut v: Vec<String> = p
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(n) => n.to_str().map(String::from),
            std::path::Component::ParentDir => Some("..".into()),
            _ => None,
        })
        .collect();
    v.reverse();
    v
}
