// NONOS Operating System (AGPL-3.0-or-later)
//! remove_dir_all removes a link it is given or meets, never the tree the
//! link names, over a store that follows a link as the file service does.

use std::io::{self, ErrorKind};
use std::path;

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/remove_dir_all.rs"]
mod remove_dir_all;

#[path = "vfs_remove_tree/store.rs"]
mod store;
use store::{names, plant, rmdir, stat, sys, unlink, Node};

const TREE_AND_LINKS: [(&str, Node); 6] = [
    ("/tmp/t", Node::Dir),
    ("/tmp/t/a", Node::File),
    ("/tmp/t/sub", Node::Dir),
    ("/tmp/t/sub/b", Node::File),
    ("/tmp/keep", Node::Dir),
    ("/tmp/keep/c", Node::File),
];

#[test]
fn a_link_given_is_removed_alone() -> io::Result<()> {
    plant(&TREE_AND_LINKS);
    plant(&[("/tmp/l", Node::Link("/tmp/t"))]);
    remove_dir_all::remove_dir_all(path::Path::new("/tmp/l"))?;
    assert_eq!(
        names(),
        ["/tmp/keep", "/tmp/keep/c", "/tmp/t", "/tmp/t/a", "/tmp/t/sub", "/tmp/t/sub/b"]
    );
    Ok(())
}

#[test]
fn a_link_met_in_the_walk_is_unlinked_and_its_target_kept() -> io::Result<()> {
    plant(&TREE_AND_LINKS);
    plant(&[("/tmp/t/sub/m", Node::Link("/tmp/keep"))]);
    remove_dir_all::remove_dir_all(path::Path::new("/tmp/t"))?;
    assert_eq!(names(), ["/tmp/keep", "/tmp/keep/c"]);
    Ok(())
}

#[test]
fn a_missing_tree_is_not_found() {
    let error = remove_dir_all::remove_dir_all(path::Path::new("/tmp/none")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}
