// NONOS Operating System (AGPL-3.0-or-later)
//! `create_dir_all` of std for a rooted caller, over `stat.rs` and
//! `root_dir.rs` of nonos-std and a store behind the root gate: a folder at
//! or above the root, which the gate refuses, is taken as the folder that
//! is there, as on Linux, and a refusal anywhere else stays a refusal
//! (`walk.rs` holds the walk of std).

#[path = "../../../toolchain/nonos-std/sys/pal/nonos/errno.rs"]
pub mod errno;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/root_dir.rs"]
mod root_dir;
#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/stat.rs"]
mod stat;
#[path = "vfs_create_dir_all/store.rs"]
mod store;
#[path = "vfs_create_dir_all/sys.rs"]
mod sys;
#[path = "vfs_create_dir_all/walk.rs"]
mod walk;

use std::io::{self, ErrorKind};
use std::path::{self, Path};
use store::STORE;
use sys::fs::nonos::transport::STORED;
use walk::{create_dir_all, is_dir, mkdir};

const R: &str = "/tmp/rustc/w.1";

/// A store with the folders `dirs`, its caller rooted at `root`.
fn store(dirs: &[&str], root: Option<&str>, sealed: &[&str]) {
    STORE.with(|s| {
        let mut s = s.borrow_mut();
        s.dirs = dirs.iter().map(|d| (*d).to_owned()).collect();
        s.root = root.map(str::to_owned);
        s.sealed = sealed.iter().map(|d| (*d).to_owned()).collect();
    });
}

fn made(p: &str) -> bool {
    STORE.with(|s| s.borrow().dirs.contains(p))
}

#[test]
fn every_folder_at_or_above_the_root_is_there() {
    store(&[R], Some(R), &[]);
    for p in ["/tmp", "/tmp/rustc", R] {
        assert!(create_dir_all(Path::new(p)).is_ok(), "{p}");
    }
    let deep = format!("{R}/target/debug/deps");
    create_dir_all(Path::new(&deep)).expect("below the root");
    assert!(made(&deep) && made(&format!("{R}/target")), "the folders below the root are made");
}

#[test]
fn a_single_mkdir_above_the_root_is_eexist() {
    store(&[R], Some(R), &[]);
    let e = mkdir(Path::new("/tmp/rustc")).expect_err("the folder is there");
    assert_eq!((e.kind(), e.raw_os_error()), (ErrorKind::AlreadyExists, Some(17)));
    assert!(is_dir(Path::new("/tmp")) && is_dir(Path::new("/")));
    assert!(stat::lstat(Path::new("/tmp")).is_ok_and(|a| a.1), "no link, a folder");
    assert!(stat::exists(Path::new("/tmp/rustc")).expect("above the root"));
}

#[test]
fn a_folder_beside_the_root_stays_refused() {
    store(&[R], Some(R), &[]);
    for p in ["/tmp/rust", "/tmp/rustc/w", "/tmp/other/x", "/opt"] {
        let e = create_dir_all(Path::new(p)).expect_err(p);
        assert_eq!(e.kind(), ErrorKind::PermissionDenied, "{p}");
        let e = stat::stat(Path::new(p)).err().expect(p);
        assert_eq!(e.kind(), ErrorKind::PermissionDenied, "{p}");
    }
}

#[test]
fn a_refusal_below_the_root_stays() {
    let sealed = format!("{R}/sealed");
    store(&[R, &sealed], Some(R), &[&sealed]);
    let e = create_dir_all(Path::new(&format!("{sealed}/x/y"))).expect_err("sealed");
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert!(!made(&format!("{sealed}/x")));
}

#[test]
fn what_the_store_answers_wins() {
    store(&[R], Some(R), &[]);
    let root = stat::stat(Path::new(R)).expect("the root");
    assert_eq!((root.0, root.1), (STORED, true), "the root is stated by the store");
    assert_eq!(stat::stat(Path::new("/tmp")).expect("above").0, 0, "read as a folder");
    store(&[], Some(R), &[]);
    let e = stat::stat(Path::new(R)).err().expect("a root the store lost");
    assert_eq!(e.kind(), ErrorKind::NotFound);
    let e = mkdir(Path::new(R)).expect_err("a root the store lost, and its parent");
    assert_eq!(e.kind(), ErrorKind::NotFound);
}

#[test]
fn an_unrooted_caller_walks_as_on_linux() {
    store(&["/tmp"], None, &["/tmp/sealed"]);
    create_dir_all(Path::new("/tmp/a/b")).expect("unrooted");
    assert!(made("/tmp/a/b"));
    store(&["/tmp", "/tmp/sealed"], None, &["/tmp/sealed"]);
    let e = create_dir_all(Path::new("/tmp/sealed/x")).expect_err("sealed");
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
}
