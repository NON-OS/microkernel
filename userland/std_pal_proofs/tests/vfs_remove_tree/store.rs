// NONOS Operating System (AGPL-3.0-or-later)
//! A store of directories, files and links for remove_dir_all, and the
//! rmdir, unlink, lstat and readdir it calls over it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Debug)]
pub enum Node {
    Dir,
    File,
    Link(&'static str),
}

thread_local!(pub static TREE: RefCell<BTreeMap<PathBuf, Node>> = const { RefCell::new(BTreeMap::new()) });

pub fn plant(nodes: &[(&str, Node)]) {
    TREE.with(|t| t.borrow_mut().extend(nodes.iter().map(|(p, n)| (PathBuf::from(p), n.clone()))));
}

pub fn names() -> Vec<String> {
    TREE.with(|t| t.borrow().keys().map(|p| p.display().to_string()).collect())
}

fn take(p: &Path, want_dir: bool) -> io::Result<()> {
    TREE.with(|t| match t.borrow_mut().remove(p) {
        Some(Node::Dir) if !want_dir => Err(ErrorKind::IsADirectory.into()),
        Some(_) => Ok(()),
        None => Err(ErrorKind::NotFound.into()),
    })
}

// The link at the last component is followed, as LIST follows it.
pub fn followed(p: &Path) -> PathBuf {
    match TREE.with(|t| t.borrow().get(p).cloned()) {
        Some(Node::Link(to)) => PathBuf::from(to),
        _ => p.to_path_buf(),
    }
}

pub mod rmdir {
    pub fn rmdir(p: &std::path::Path) -> std::io::Result<()> {
        super::take(p, true)
    }
}

pub mod unlink {
    pub fn unlink(p: &std::path::Path) -> std::io::Result<()> {
        super::take(p, false)
    }
}

pub mod stat {
    pub struct Attr(bool);

    impl Attr {
        pub fn file_type(&self) -> &Self {
            self
        }

        pub fn is_symlink(&self) -> bool {
            self.0
        }
    }

    pub fn lstat(p: &std::path::Path) -> std::io::Result<Attr> {
        match super::TREE.with(|t| t.borrow().get(p).cloned()) {
            Some(node) => Ok(Attr(matches!(node, super::Node::Link(_)))),
            None => Err(std::io::ErrorKind::NotFound.into()),
        }
    }
}

pub mod sys {
    pub mod fs {
        pub mod nonos {
            pub mod dir {
                use crate::store::{followed, Node, TREE};
                use std::path::{Path, PathBuf};

                pub struct DirEntry {
                    pub name: PathBuf,
                    pub is_dir: bool,
                }

                pub fn readdir(p: &Path) -> std::io::Result<Vec<std::io::Result<DirEntry>>> {
                    let dir = followed(p);
                    let tree = TREE.with(|t| t.borrow().clone());
                    let kids = tree.iter().filter(|(k, _)| k.parent() == Some(dir.as_path()));
                    let entry = |(k, n): (&PathBuf, &Node)| {
                        let name = PathBuf::from(k.file_name().unwrap_or_default());
                        Ok(DirEntry { name, is_dir: *n == Node::Dir })
                    };
                    Ok(kids.map(entry).collect())
                }
            }
        }
    }
}
