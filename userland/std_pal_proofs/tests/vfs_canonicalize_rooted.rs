// NONOS Operating System (AGPL-3.0-or-later)
//! canonicalize for a rooted caller: no request for a prefix at or above
//! the file root, and below it a refused readlink decided by a stat that
//! does not follow, as realpath of the C library decides it. `R` is a run,
//! `C` the root of its first child: the tool at `R` meets a link of `C`.

#![feature(io_error_more)]

use std::io::{self, ErrorKind};
use std::path::{self, Path, PathBuf};
use std::{ffi, str, vec};

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/canon_walk.rs"]
pub mod canon_walk;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/canonicalize.rs"]
pub mod canonicalize;
#[path = "vfs_canonicalize/model.rs"]
mod model;
#[path = "vfs_canonicalize/sys.rs"]
pub mod sys;

use model::{plant, with, Node, ME};

mod links {
    pub fn readlink(p: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
        crate::model::with(|m| m.readlink(p))
    }
}

const TREE: [(&str, Node); 6] = [
    ("/tmp", Node::Dir),
    ("/tmp/d", Node::Dir),
    ("/tmp/d/e", Node::Dir),
    ("/tmp/d/e/f", Node::File),
    ("/tmp/w", Node::Dir),
    ("/tmp/w/a", Node::Dir),
];

const R: &str = "/tmp/rustc/w.1";

const RUN: [(&str, Node); 6] = [
    ("/tmp/rustc", Node::Dir),
    ("/tmp/rustc/w.1", Node::Dir),
    ("/tmp/rustc/w.1/child", Node::Dir),
    ("/tmp/rustc/w.1/child/1", Node::Dir),
    ("/tmp/rustc/w.1/child/1/d", Node::Dir),
    ("/tmp/rustc/w.1/child/1/x", Node::File),
];

fn canon(p: &str) -> io::Result<PathBuf> {
    canonicalize::canonicalize(Path::new(p))
}

fn calls() -> Vec<(char, String)> {
    with(|m| m.calls.iter().map(|(c, p)| (*c, p.display().to_string())).collect())
}

fn rooted(root: &'static str, readlink: bool) {
    with(|m| (m.root, m.rooted_readlink) = (Some(root), readlink));
}

#[test]
fn no_prefix_at_or_above_the_root_is_asked() -> io::Result<()> {
    plant(&TREE);
    plant(&[("/tmp/w/l", Node::Link("a", ME))]);
    rooted("/tmp/w", true);
    assert_eq!(canon("/tmp/w/l")?, PathBuf::from("/tmp/w/a"));
    assert_eq!(canon("/tmp/w")?, PathBuf::from("/tmp/w"));
    assert_eq!(canon("/tmp/w/..")?, PathBuf::from("/tmp"));
    let asked: Vec<_> = calls().into_iter().map(|(_, p)| p).collect();
    assert_eq!(asked, ["/tmp/w/l", "/tmp/w/a"]);
    Ok(())
}

#[test]
fn a_rooted_caller_refused_readlink_is_answered_by_a_stat() -> io::Result<()> {
    plant(&TREE);
    plant(&[("/tmp/w/theirs", Node::Link("a", ME + 1))]);
    rooted("/tmp/w", false);
    assert_eq!(canon("/tmp/w/a")?, PathBuf::from("/tmp/w/a"));
    assert_eq!(canon("/tmp/w/none").unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(canon("/tmp/w/theirs").unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert_eq!(canon("/tmp/d").unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert!(calls().iter().all(|(_, p)| !["/", "/tmp", "/tmp/w"].contains(&p.as_str())));
    Ok(())
}

#[test]
fn a_link_of_the_child_refused_to_the_tool_is_an_error_not_a_folder() {
    plant(&TREE);
    plant(&RUN);
    plant(&[("/tmp/rustc/w.1/child/1/m", Node::Link("d", ME + 1))]);
    rooted(R, true);
    let e = canon("/tmp/rustc/w.1/child/1/m/../x").expect_err("a link the tool may not read");
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert!(calls().contains(&('l', format!("{R}/child/1/m"))), "the stat decides");
}

#[test]
fn with_readlink_shut_an_ordinary_path_below_the_root_resolves() -> io::Result<()> {
    plant(&TREE);
    plant(&RUN);
    rooted(R, false);
    assert_eq!(canon("/tmp/rustc/w.1/child/1/d/../x")?, PathBuf::from(format!("{R}/child/1/x")));
    let looked = calls().iter().filter(|(op, _)| *op == 'l').count();
    assert_eq!(looked, 4, "child, 1, d and x each looked at once: {:?}", calls());
    Ok(())
}
