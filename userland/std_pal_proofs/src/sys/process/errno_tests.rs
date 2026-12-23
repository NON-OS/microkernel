// NONOS Operating System (AGPL-3.0-or-later)
//! A process call std makes answers a Linux errno, and std carries it as
//! the raw OS error, as execve and `posix_spawn` give theirs (`calls.rs`):
//! every errno `MkProcSpawn` answers, read here from the source of the kernel
//! (its errno table and each file that decides what the call returns), and
//! every errno abi/syscalls.toml names. ENOTSUP, -95, which the copy form
//! answers, is a Linux errno [errors] does not name. A code past the errno
//! range is no errno, and says what refused.

use super::calls::errno;
use crate::os_error_tests::{kernel_errnos, number, table};
use std::io::{self, ErrorKind};

const TABLE: &str = include_str!("../../../../../src/syscall/microkernel/errnos.rs");
const RULE: &str = include_str!("../../../../../src/process/core/start_env.rs");
/// The call, its four forms, and the copies and the hold before them.
const CALL: [&str; 8] = [
    include_str!("../../../../../src/syscall/microkernel/proc_spawn/call.rs"),
    include_str!("../../../../../src/syscall/microkernel/proc_spawn/named.rs"),
    include_str!("../../../../../src/syscall/microkernel/proc_spawn/tool.rs"),
    include_str!("../../../../../src/syscall/microkernel/proc_spawn/errno.rs"),
    include_str!("../../../../../src/syscall/microkernel/proc_spawn/local.rs"),
    include_str!("../../../../../src/syscall/microkernel/proc_spawn/copy.rs"),
    include_str!("../../../../../src/syscall/microkernel/capsule_load/copy.rs"),
    include_str!("../../../../../src/syscall/microkernel/capsule_load/hold.rs"),
];

/// The names after `ERRNO_` in `text`, each once.
fn names(text: &str) -> Vec<String> {
    let mut found: Vec<String> = text
        .split("ERRNO_")
        .skip(1)
        .map(|rest| rest.chars().take_while(char::is_ascii_uppercase).collect())
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The value `const ERRNO_<name>: i64 = <value>;` gives it, in any of `texts`.
fn value(name: &str, texts: &[&str]) -> i64 {
    let key = format!("const ERRNO_{name}: i64 = ");
    let line = texts.iter().find_map(|t| t.split(key.as_str()).nth(1));
    let digits = line.and_then(|rest| rest.split(';').next());
    digits.and_then(|d| d.trim().parse().ok()).unwrap_or_else(|| panic!("no value for {name}"))
}

/// The errnos of the environment rule, which the call answers as
/// `refused.errno()`: each `Self::<variant> => <errno>,` of its `errno`.
fn rule_errnos() -> Vec<(String, i64)> {
    let body = RULE.split("pub fn errno(self) -> i64 {").nth(1).unwrap_or_default();
    let body = body.split('}').next().unwrap_or_default();
    let arms = body.split("Self::").skip(1).filter_map(|arm| arm.split_once(" => "));
    arms.map(|(v, rc)| {
        (v.to_string(), rc.split(',').next().and_then(|n| n.parse().ok()).unwrap_or(0))
    })
    .collect()
}

fn answered() -> Vec<(String, i64)> {
    let sources: Vec<&str> = CALL.iter().copied().chain([TABLE]).collect();
    let pair = |name: String| (value(&name, &sources), name);
    let mut found: Vec<(String, i64)> =
        names(&CALL.concat()).into_iter().map(pair).map(|(rc, name)| (name, rc)).collect();
    let new: Vec<_> =
        rule_errnos().into_iter().filter(|(_, rc)| found.iter().all(|f| f.1 != *rc)).collect();
    found.extend(new);
    found
}

/// That `e` is the raw OS error `n`, of the kind Linux gives it.
pub(super) fn is_raw(e: &io::Error, n: i32) -> bool {
    e.raw_os_error() == Some(n) && e.kind() == io::Error::from_raw_os_error(n).kind()
}

#[test]
fn every_errno_the_spawn_answers_is_its_raw_os_error() {
    let answered = answered();
    let want = [
        "ACCES", "AGAIN", "BUSY", "FAULT", "INVAL", "NOENT", "NOEXEC", "NOMEM", "NOTSUP", "PERM",
        "SRCH", "TooBig",
    ];
    assert_eq!(answered.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), want);
    for (name, rc) in &answered {
        let n = i32::try_from(-rc).expect("an errno");
        assert!(table().iter().any(|(_, linux)| *linux == n), "{name} ({rc}) is a Linux errno");
        assert!(is_raw(&errno(*rc, "refused"), n), "{name} ({rc})");
    }
    let linux = [("ACCES", "EACCES"), ("NOEXEC", "ENOEXEC"), ("TooBig", "E2BIG")];
    for (name, linux) in linux.into_iter().chain([("NOENT", "ENOENT"), ("AGAIN", "EAGAIN")]) {
        let rc = answered.iter().find(|(n, _)| n == name).expect(name).1;
        assert_eq!(-rc, i64::from(number(linux)), "{name} is {linux}");
    }
}

#[test]
fn every_errno_the_abi_names_is_carried_raw() {
    let mut seen = 0;
    for (name, n) in kernel_errnos() {
        assert!(is_raw(&errno(-i64::from(n), "refused"), n), "{name}");
        seen += 1;
    }
    assert!(seen >= 20, "read {seen}");
}

#[test]
fn a_code_past_the_errno_range_says_what_refused() {
    for rc in [0, 1, 4532, -4096, i64::MIN, i64::MAX, -(1 << 32) - 13] {
        let e = errno(rc, "MkKill refused");
        let got = (e.kind(), e.raw_os_error(), e.to_string());
        assert_eq!(got, (ErrorKind::Other, None, "MkKill refused".into()), "{rc}");
    }
}
