// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn gone() -> io::Result<PathBuf> {
    Err(io::Error::from(io::ErrorKind::PermissionDenied))
}

#[test]
fn the_path_std_finds_is_kept() {
    assert_eq!(
        this(Ok(PathBuf::from("/b/rustc-test")), Some("x")),
        Ok(PathBuf::from("/b/rustc-test"))
    );
}

#[test]
fn a_bare_name_with_no_proc_self_exe_is_its_image_in_the_store() {
    assert_eq!(this(gone(), Some("rustc-test")), Ok(PathBuf::from("/capsules/rustc-test.elf")));
}

#[test]
fn a_path_or_no_name_with_no_proc_self_exe_is_refused() {
    for argv0 in [Some("/tmp/rustc-test"), Some("a/b"), Some(""), Some(".."), None] {
        let refused = this(gone(), argv0).expect_err("refused");
        assert!(refused.starts_with("this program is not found: "), "{refused}");
    }
}
