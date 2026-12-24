// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The environment a start is given (nonos_shell::start_env): exported
//! variables alone, assignments for one start, HOME the default, names
//! checked as the kernel checks them, and its bounds.

use nonos_shell::session::{MAX_VALUE, MAX_VARS, VAR_REFUSED};
use nonos_shell::start_env::{
    assign, assignment, env_blob, environment, export, is_var_name, ENV_BYTES_MAX, ENV_NAME_MAX,
    ENV_REFUSED, ENV_VARS_MAX, EXPORT_UNSET, NOT_A_NAME,
};
use nonos_shell::start_lead::split;

type Vars = Vec<(Vec<u8>, Vec<u8>)>;

fn pair(name: &str, value: &str) -> (Vec<u8>, Vec<u8>) {
    (name.as_bytes().to_vec(), value.as_bytes().to_vec())
}

/// The terminal as it starts: HOME set and exported, nothing else.
fn fresh() -> (Vars, Vec<Vec<u8>>) {
    (vec![pair("HOME", "/home/nonos")], vec![b"HOME".to_vec()])
}

fn text(words: &[Vec<u8>]) -> Vec<String> {
    words.iter().map(|w| String::from_utf8_lossy(w).into_owned()).collect()
}

#[test]
fn home_alone_is_exported_by_default_and_a_set_variable_stays() {
    let (mut vars, exported) = fresh();
    assign(&mut vars, b"TOKEN", b"secret").expect("set");
    let env = environment(&vars, &exported, &[]).expect("in bounds");
    assert_eq!(text(&env), ["HOME=/home/nonos"], "a variable set but not exported stays");
}

#[test]
fn export_marks_a_set_variable_or_sets_and_marks_one() {
    let (mut vars, mut exported) = fresh();
    assign(&mut vars, b"EDITOR", b"ed").expect("set");
    export(&mut vars, &mut exported, b"EDITOR").expect("a set variable");
    export(&mut vars, &mut exported, b"LANG=C").expect("set and marked");
    export(&mut vars, &mut exported, b"LANG=C.UTF-8").expect("set again");
    assert_eq!(exported, [&b"HOME"[..], b"EDITOR", b"LANG"], "marked once");
    let env = environment(&vars, &exported, &[]).expect("in bounds");
    assert_eq!(text(&env), ["HOME=/home/nonos", "EDITOR=ed", "LANG=C.UTF-8"]);
    assert_eq!(export(&mut vars, &mut exported, b"NOPE"), Err(EXPORT_UNSET));
    for bad in [&b"1X"[..], b"A-B", b"", b"1X=2", b"=v"] {
        assert_eq!(export(&mut vars, &mut exported, bad), Err(NOT_A_NAME), "{bad:?}");
    }
    let long = "N".repeat(ENV_NAME_MAX + 1);
    assert_eq!(export(&mut vars, &mut exported, long.as_bytes()), Err(NOT_A_NAME));
    // One name rule for `set` and `export`: a name a start carries.
    assert!(is_var_name(&long.as_bytes()[1..]) && !is_var_name(long.as_bytes()));
}

#[test]
fn an_assignment_before_a_command_is_for_that_start_alone() {
    let (vars, exported) = fresh();
    let args: [&[u8]; 4] = [b"A=1", b"HOME=/tmp", b"tokei", b"B=2"];
    assert_eq!(split(b"A=1 HOME=/tmp tokei B=2").map(|s| s.0.len()), Ok(2), "the leading words");
    let extra: Vars = args[..2]
        .iter()
        .filter_map(|w| assignment(w))
        .map(|(n, v)| (n.to_vec(), v.to_vec()))
        .collect();
    let env = environment(&vars, &exported, &extra).expect("in bounds");
    assert_eq!(text(&env), ["A=1", "HOME=/tmp"], "HOME replaced, A added");
    assert_eq!(vars, fresh().0, "nothing stored");
    assert_eq!(assignment(b"1A=x"), None);
    assert_eq!(assignment(b"A"), None);
    assert_eq!(assignment(b"A=b=c"), Some((&b"A"[..], &b"b=c"[..])));
}

#[test]
fn the_environment_is_held_to_the_kernel_bounds() {
    let (mut vars, mut exported) = fresh();
    for i in 1..ENV_VARS_MAX {
        export(&mut vars, &mut exported, format!("V{i}=1").as_bytes()).expect("set");
    }
    assert_eq!(environment(&vars, &exported, &[]).map(|e| e.len()), Ok(ENV_VARS_MAX));
    let extra = vec![pair("ONE", "more")];
    assert_eq!(environment(&vars, &exported, &extra), Err(ENV_REFUSED), "one past the count");
    let (vars, exported) = fresh();
    // Words of 1024 bytes with the NUL, the last 17 short for the HOME of fresh().
    let full = |last: usize| -> Vars {
        let n = ENV_BYTES_MAX / 1024;
        let len = |i| if i + 1 == n { last } else { 1019 };
        (0..n).map(|i| pair(&format!("V{i:02}"), &"v".repeat(len(i)))).collect()
    };
    let blob = env_blob(&environment(&vars, &exported, &full(1019 - 17)).expect("fits"));
    assert_eq!(blob.len(), ENV_BYTES_MAX, "HOME=/home/nonos takes the 17 bytes left");
    let past = full(1019 - 16);
    assert_eq!(environment(&vars, &exported, &past), Err(ENV_REFUSED), "one byte past");
}

#[test]
fn a_session_holds_its_variables_to_their_bounds() {
    let mut vars = Vars::new();
    assert_eq!(assign(&mut vars, b"A", "v".repeat(MAX_VALUE + 1).as_bytes()), Err(VAR_REFUSED));
    for i in 0..MAX_VARS {
        assign(&mut vars, format!("V{i}").as_bytes(), b"1").expect("in bounds");
    }
    assert_eq!(assign(&mut vars, b"MORE", b"1"), Err(VAR_REFUSED));
    assign(&mut vars, b"V0", b"2").expect("a set one changes");
    assert_eq!(env_blob(&[b"A=1".to_vec(), b"B=".to_vec()]), b"A=1\0B=\0");
}
