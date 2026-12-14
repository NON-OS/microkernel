// NONOS Operating System (AGPL-3.0-or-later)
//! Which program a Command names and the root its child is asked
//! (process/nonos/program.rs), with the working directory of
//! pal/nonos/cwd.rs: a name with a `/` is a path, the working directory
//! before a relative one; a name with `.elf` is the same program; a bare
//! name is looked for in PATH, else under /capsules. The root is
//! NONOS_FILE_ROOT as the child sees it, else its working directory, else
//! this one, each made absolute with no `.` or `..` left. Only this test
//! sets the working directory: every other path here is absolute.

use super::program::{base, file_root};
use crate::sys::pal::{cwd, local_spawn};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[test]
fn a_program_is_named_by_its_path_or_found_in_path() {
    cwd::set(PathBuf::from("/w"));
    let os = OsStr::new;
    assert_eq!(base(os("sub/prog"), None), Path::new("/w/sub/prog"));
    assert_eq!(base(os("/a/./b/../prog.elf"), None), Path::new("/a/prog"));
    assert_eq!(base(os("prog.elf"), None), Path::new("/capsules/prog"));
    let dir = std::env::temp_dir().join(format!("std-program-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("found.elf"), b"image").unwrap();
    let path = format!("/nowhere::{}", dir.display());
    let found = base(os("found"), Some(os(&path)));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(found, dir.join("found"));
    assert_eq!(base(os("lost"), Some(os(&path))), Path::new("/capsules/lost"));
}

#[test]
fn the_root_is_the_variable_else_the_child_else_this_directory() {
    cwd::set(PathBuf::from("/w"));
    let (named, child) = (OsStr::new("/run/child/1/./out/.."), Path::new("/run/child/2"));
    assert_eq!(file_root(Some(named), Some(child)), b"/run/child/1");
    assert_eq!(file_root(None, Some(child)), b"/run/child/2");
    assert_eq!(file_root(None, Some(Path::new("child/3"))), b"/w/child/3");
    assert_eq!(file_root(None, None), b"/w");
    assert_eq!(local_spawn::FILE_ROOT_VAR, "NONOS_FILE_ROOT");
}
