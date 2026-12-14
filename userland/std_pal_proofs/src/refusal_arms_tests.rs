// NONOS Operating System (AGPL-3.0-or-later)
//! A line of std says no more than its errno does. The errno table of
//! MkProcSpawn is read here arm by arm: the line of an errno must cover
//! every load error the kernel answers it for, so EACCES, which also stands
//! for every failed install, is not told as a refused proof alone. And the
//! spawn of std returns that line.

use crate::refusal::reason;
use crate::refusal_tests::value;

const TABLE: &str = include_str!("../../../src/syscall/microkernel/errnos.rs");
const ERRNOS: &str = include_str!("../../../src/syscall/microkernel/proc_spawn/errno.rs");

/// Each arm of the errno table of the call (proc_spawn/errno.rs), as the
/// pattern after `LoadError::` and the errno name it answers.
fn arms() -> Vec<(String, String)> {
    let body = ERRNOS.split("match e {").nth(1).unwrap_or_default();
    let mut found = Vec::new();
    for arm in body.split("=> ERRNO_").collect::<Vec<_>>().windows(2) {
        let name: String = arm[1].chars().take_while(char::is_ascii_uppercase).collect();
        for pattern in arm[0].split("LoadError::").skip(1) {
            let end = pattern.find([' ', '\n']).unwrap_or(pattern.len());
            found.push((pattern[..end].to_string(), name.clone()));
        }
    }
    found
}

/// What the line of an errno must say for each load error it stands for.
const SAYS: [(&str, &str); 15] = [
    ("Manifest", "manifest"),
    ("EmptyImage", "an empty"),
    ("FileRoot", "file root"),
    ("ReservedName", "a reserved name"),
    ("BeyondParent", "past this process"),
    ("BeyondCeiling", "the local ceiling"),
    ("Busy", "every endpoint pair"),
    ("Limit", "as many children"),
    ("Spawn(SpawnError::Killed)", "killed"),
    ("Spawn(SpawnError::ElfLoad)", "not an image the loader maps"),
    ("CopyEndpoint", "registers its service"),
    ("TrustAnchor", "not admitted"),
    ("NotLocalBuild", "not admitted"),
    ("NotAdmittedCopy", "not admitted"),
    // Every other failure of the spawn, a refused proof or a failed install.
    ("Spawn(_)", "or the kernel did not install it"),
];

#[test]
fn a_line_covers_every_load_error_its_errno_stands_for() {
    let arms = arms();
    let known: Vec<&str> = arms.iter().map(|(pattern, _)| pattern.as_str()).collect();
    assert_eq!(known, SAYS.map(|(pattern, _)| pattern), "the arms of proc_spawn/errno.rs");
    for ((pattern, name), (_, says)) in arms.iter().zip(SAYS) {
        let line = reason(value(name, &[ERRNOS, TABLE]));
        assert!(line.contains(says), "{pattern} answers {name}: {line}");
    }
}

#[test]
fn a_refused_spawn_returns_the_line_of_its_errno() {
    let spawn = include_str!("../../../toolchain/nonos-std/sys/process/nonos/spawn.rs");
    let asked = spawn.split("let pid = form::ask(").nth(1).and_then(|rest| rest.split(".map_err(").nth(1));
    let refused = asked.and_then(|rest| rest.split(")?;").next());
    assert_eq!(refused, Some("|rc| errno(rc, refusal::reason(rc))"));
}
