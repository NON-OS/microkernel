// NONOS Operating System (AGPL-3.0-or-later)
//! The raw OS errors of std (toolchain/nonos-std sys/pal/nonos/errno.rs and
//! sys/io/error/nonos/): every errno abi/services.toml and abi/syscalls.toml
//! name is in the table with its Linux number, every errno decodes to the
//! kind the std of Linux decodes it to, and each named one reads as the
//! text that std shows. The host std is that of Linux, so it is the oracle.

#[path = "../../../toolchain/nonos-std/sys/io/error/nonos/kind.rs"]
mod kind;
#[path = "../../../toolchain/nonos-std/sys/io/error/nonos/text.rs"]
mod text;

use crate::net_consts_tests::section;
use std::io;

const ERRNO_RS: &str = include_str!("../../../toolchain/nonos-std/sys/pal/nonos/errno.rs");
const SYSCALLS: &str = include_str!("../../../abi/syscalls.toml");

/// Each `pub const NAME: i32 = N;` of errno.rs.
pub(crate) fn table() -> Vec<(&'static str, i32)> {
    let named = |l: &'static str| {
        let (name, n) = l.strip_prefix("pub const ")?.strip_suffix(';')?.split_once(": i32 = ")?;
        Some((name, n.parse().ok()?))
    };
    ERRNO_RS.lines().filter_map(named).collect()
}

pub(crate) fn number(name: &str) -> i32 {
    table().into_iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}")).1
}

/// The text the std of Linux shows for `n`, without its "(os error n)".
fn linux_text(n: i32) -> String {
    let shown = io::Error::from_raw_os_error(n).to_string();
    shown.strip_suffix(&format!(" (os error {n})")).expect("an os error").to_string()
}

#[test]
fn every_errno_decodes_as_linux_decodes_it() {
    for n in 0..=200 {
        let linux = io::Error::from_raw_os_error(n).kind();
        assert_eq!(kind::decode_error_kind(n), linux, "errno {n}");
        assert_eq!(kind::is_interrupted(n), linux == io::ErrorKind::Interrupted, "errno {n}");
    }
}

#[test]
fn every_errno_of_the_table_reads_as_linux_words_it() {
    let table = table();
    assert!(table.len() >= 56, "the table names {}", table.len());
    for (name, n) in table {
        assert_eq!(text::error_string(n), linux_text(n), "{name} ({n})");
    }
    for n in [0, 200] {
        assert_eq!(text::error_string(n), linux_text(n), "{n}");
    }
}

/// The `NAME = -N` lines of `body`, its errnos.
fn negated(body: &'static str) -> impl Iterator<Item = (&'static str, i32)> {
    body.lines().filter_map(|l| {
        let (name, n) = l.split('#').next()?.split_once('=')?;
        Some((name.trim(), n.trim().strip_prefix('-')?.parse().ok()?))
    })
}

/// The errnos `[errors]` of abi/syscalls.toml names, every call answers.
pub(crate) fn kernel_errnos() -> impl Iterator<Item = (&'static str, i32)> {
    let errors = SYSCALLS.split("\n[errors]\n").nth(1).expect("[errors]").split("\n[").next();
    negated(errors.expect("body"))
}

#[test]
fn every_errno_the_abi_names_has_its_number() {
    let mut seen = 0;
    for (name, n) in kernel_errnos().chain(negated(section("vfs.status"))) {
        assert_eq!(number(name), n, "{name}");
        seen += 1;
    }
    assert!(seen >= 40, "read {seen}");
    let sockets = section("sockets.status");
    let quoted = sockets.split('"').skip(1).step_by(2).filter(|w| w.starts_with('E'));
    for name in quoted {
        number(name);
    }
}
