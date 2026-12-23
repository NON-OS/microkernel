// NONOS Operating System (AGPL-3.0-or-later)
//! canonicalize walks a path as realpath of the C library does: each prefix
//! below the file root through readlink, a link replaced by its target, and
//! no request for a prefix at or above the root.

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
fn a_link_on_the_way_is_replaced_and_dotdot_climbs_from_its_target() -> io::Result<()> {
    plant(&TREE);
    plant(&[("/tmp/l", Node::Link("d/e", ME)), ("/tmp/abs", Node::Link("/tmp/d", ME))]);
    assert_eq!(canon("/tmp/l/f")?, PathBuf::from("/tmp/d/e/f"));
    assert_eq!(canon("/tmp/l/..")?, PathBuf::from("/tmp/d"));
    assert_eq!(canon("/tmp/abs/e/../e/./f")?, PathBuf::from("/tmp/d/e/f"));
    assert!(calls().iter().all(|(op, _)| *op == 'r'), "every prefix read, no stat");
    Ok(())
}

#[test]
fn a_chain_of_links_resolves_and_a_cycle_is_a_loop() -> io::Result<()> {
    plant(&TREE);
    plant(&[("/tmp/a", Node::Link("b", ME)), ("/tmp/b", Node::Link("/tmp/d/e", ME))]);
    plant(&[("/tmp/x", Node::Link("y", ME)), ("/tmp/y", Node::Link("x", ME))]);
    assert_eq!(canon("/tmp/a/f")?, PathBuf::from("/tmp/d/e/f"));
    assert_eq!(canon("/tmp/x").unwrap_err().kind(), ErrorKind::FilesystemLoop);
    Ok(())
}

#[test]
fn thirty_nine_links_resolve_and_the_fortieth_is_a_loop() -> io::Result<()> {
    plant(&TREE);
    let names: Vec<&'static str> = (0..41).map(|i| &*format!("/tmp/n{i}").leak()).collect();
    for i in 0..40 {
        plant(&[(names[i], Node::Link(names[i + 1], ME))]);
    }
    plant(&[(names[40], Node::Dir)]);
    assert_eq!(canon(names[1])?, PathBuf::from(names[40]));
    assert_eq!(canon(names[0]).unwrap_err().kind(), ErrorKind::FilesystemLoop);
    Ok(())
}

#[test]
fn a_link_of_another_process_or_a_missing_name_is_refused() {
    plant(&TREE);
    plant(&[("/tmp/theirs", Node::Link("/tmp/d", ME + 1))]);
    assert_eq!(canon("/tmp/theirs/e").unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert_eq!(canon("/tmp/d/none").unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(canon("").unwrap_err().kind(), ErrorKind::NotFound);
}

#[test]
fn a_relative_path_starts_at_the_working_directory() -> io::Result<()> {
    plant(&TREE);
    with(|m| m.cwd = "/tmp/d");
    assert_eq!(canon("e/../e/f")?, PathBuf::from("/tmp/d/e/f"));
    Ok(())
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
