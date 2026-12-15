// NONOS Operating System (AGPL-3.0-or-later)
//! Every errno MkProcSpawn answers has a line of its own in std, read here
//! from the source of the kernel: its errno table and each file that
//! decides what the call returns. An errno the call gains fails this proof
//! until std names it.

use crate::refusal::{reason, UNNAMED};

const TABLE: &str = include_str!("../../../src/syscall/microkernel/errnos.rs");
/// The call, its four forms, and the copies and the hold before them.
const CALL: [&str; 8] = [
    include_str!("../../../src/syscall/microkernel/proc_spawn/call.rs"),
    include_str!("../../../src/syscall/microkernel/proc_spawn/named.rs"),
    include_str!("../../../src/syscall/microkernel/proc_spawn/tool.rs"),
    include_str!("../../../src/syscall/microkernel/proc_spawn/errno.rs"),
    include_str!("../../../src/syscall/microkernel/proc_spawn/local.rs"),
    include_str!("../../../src/syscall/microkernel/proc_spawn/copy.rs"),
    include_str!("../../../src/syscall/microkernel/capsule_load/copy.rs"),
    include_str!("../../../src/syscall/microkernel/capsule_load/hold.rs"),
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
pub(crate) fn value(name: &str, texts: &[&str]) -> i64 {
    let key = format!("const ERRNO_{name}: i64 = ");
    let line = texts.iter().find_map(|t| t.split(key.as_str()).nth(1));
    let digits = line.and_then(|rest| rest.split(';').next());
    digits.and_then(|d| d.trim().parse().ok()).unwrap_or_else(|| panic!("no value for {name}"))
}

fn answered() -> Vec<(String, i64)> {
    let sources: Vec<&str> = CALL.iter().copied().chain([TABLE]).collect();
    let pair = |name: String| (value(&name, &sources), name);
    names(&CALL.concat()).into_iter().map(pair).map(|(rc, name)| (name, rc)).collect()
}

#[test]
fn every_errno_the_call_answers_has_a_line_of_its_own() {
    let answered = answered();
    let want = [
        "ACCES", "AGAIN", "BUSY", "FAULT", "INVAL", "NOENT", "NOEXEC", "NOMEM", "NOTSUP", "PERM",
        "SRCH",
    ];
    assert_eq!(answered.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), want);
    let mut lines = Vec::new();
    for (name, rc) in &answered {
        let line = reason(*rc);
        assert!(*rc < 0, "{name} is {rc}");
        assert!(line.starts_with(&format!("{UNNAMED}: ")), "{name}: {line}");
        assert!(!lines.contains(&line), "{name} shares the line of another errno");
        lines.push(line);
    }
}

#[test]
fn an_errno_the_call_never_answers_keeps_the_plain_line() {
    let answered: Vec<i64> = answered().into_iter().map(|(_, rc)| rc).collect();
    for rc in (-200..=0).chain([i64::MIN, 1, 4532]) {
        assert_eq!(reason(rc) == UNNAMED, !answered.contains(&rc), "{rc}");
    }
}

#[test]
fn each_line_is_fixed_text() {
    for rc in -200..=0 {
        let line = reason(rc);
        assert!(
            line.is_ascii() && line.len() <= 110 && !line.contains(['{', '\n']),
            "{rc}: {line}"
        );
    }
}
