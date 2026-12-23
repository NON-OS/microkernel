// NONOS Operating System (AGPL-3.0-or-later)
//! What std refuses beside a process call is the raw OS error of the errno
//! the kernel answers for it (`calls.rs`): EPERM without `ProcessSpawn`,
//! E2BIG past the start header limit and ECHILD for a wait on no child,
//! each the number abi/syscalls.toml gives that name. No process source
//! makes any of the three kinds from the kind alone, with no errno, so
//! spawn.rs, `start_blob.rs` and process.rs, which need the whole of std
//! to build, are held to it by their text.

use super::calls::{refusal, E2BIG, ECHILD, EPERM};
use super::errno_tests::is_raw;
use crate::net_lapse_tests::{made_from, sources};
use crate::os_error_tests::kernel_errnos;
use std::io::ErrorKind;
use std::path::Path;

const PROCESS: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../toolchain/nonos-std/sys/process/nonos");

#[test]
fn each_refusal_is_the_raw_errno_the_abi_names() {
    let want = [
        ("EPERM", EPERM, ErrorKind::PermissionDenied),
        ("E2BIG", E2BIG, ErrorKind::ArgumentListTooLong),
        ("ECHILD", ECHILD, ErrorKind::Uncategorized),
    ];
    for (name, rc, kind) in want {
        let abi = kernel_errnos().find(|(n, _)| *n == name).expect(name).1;
        assert_eq!(-rc, i64::from(abi), "{name}");
        let e = refusal(rc);
        assert!(is_raw(&e, abi), "{name}");
        assert_eq!(e.kind(), kind, "{name}");
    }
}

#[test]
fn no_process_source_makes_a_refusal_from_its_kind() {
    let mut all = Vec::new();
    sources(Path::new(PROCESS), &mut all);
    assert!(all.len() >= 18, "read {} files", all.len());
    for (path, text) in &all {
        for kind in ["PermissionDenied", "ArgumentListTooLong", "NotFound"] {
            assert_eq!(made_from(text, kind), 0, "{path} makes {kind} with no errno");
        }
    }
}
