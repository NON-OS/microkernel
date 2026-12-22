// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A load through the installer (`exec`, `install`, a store tool) carries
//! the environment a tool start gets, as the start header `nonos dev run`
//! writes, in the args of the load request; given nothing, the args are
//! the bytes they were before the header existed.

use nonos_shell::start_env::environment;

use super::dev_start::start_blob;
use super::start_env_tests::{at, flat};

#[path = "../../../capsule_terminal/src/command/builtin/nox/install/call_pack.rs"]
mod call_pack;

const ARGS: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/nox/install/run_args.rs");
const RUN: &str = include_str!("../../../capsule_terminal/src/command/builtin/nox/install/run.rs");
const PREPARE: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/nox/install/run_prepare.rs");
const EXEC: &str = include_str!("../../../capsule_terminal/src/command/builtin/nox/exec.rs");

type Vars = Vec<(Vec<u8>, Vec<u8>)>;

fn var(name: &str, value: &str) -> (Vec<u8>, Vec<u8>) {
    (name.as_bytes().to_vec(), value.as_bytes().to_vec())
}

/// The args of the load request for `sd -v`, as run_args.rs builds them.
fn sent(vars: &Vars, exported: &[Vec<u8>], extra: &Vars) -> Vec<u8> {
    let env = environment(vars, exported, extra).unwrap();
    let env: Vec<&[u8]> = env.iter().map(Vec::as_slice).collect();
    let blob = start_blob(None, &env, &[b"sd", b"-v"]).unwrap();
    let payload = call_pack::pack(b"sd", &blob);
    payload[8 + 9 + 2..].to_vec()
}

#[test]
fn an_exported_variable_and_an_assignment_reach_the_load_as_a_header() {
    let vars = vec![var("HOME", "/home/nonos"), var("TOKEN", "kept"), var("LANG", "C")];
    let exported = [b"HOME".to_vec(), b"LANG".to_vec()];
    let args = sent(&vars, &exported, &vec![var("MODE", "fast")]);
    let want = b"\x01nonos-start/1\0env=HOME=/home/nonos\0env=LANG=C\0env=MODE=fast\0\x01\0sd\0-v";
    assert_eq!(args, want.to_vec());
    assert!(!args.windows(5).any(|w| w == b"TOKEN"), "an unexported variable stays here");
}

#[test]
fn given_no_environment_the_args_are_the_bytes_of_before() {
    let args = sent(&vec![var("TOKEN", "kept")], &[], &Vec::new());
    assert_eq!(args, b"sd\0-v".to_vec());
}

#[test]
fn every_load_through_the_installer_builds_its_args_there() {
    let args = flat(ARGS);
    let given = at(&args, "letenv=environment(&state.vars,&state.exported,&state.start_env)?;");
    assert!(given < at(&args, "start_blob(None,&env,&words).ok_or(TOO_LONG)"));
    for (src, name) in [(RUN, "install"), (PREPARE, "a store tool"), (EXEC, "exec")] {
        let code = flat(src);
        let built = at(&code, "letblob=matchargv_blob(state,stem,&args[1..]){");
        assert!(built < code.find("(stem,&blob)").unwrap_or(0), "{name}");
        assert!(!code.contains("fnargv_blob("), "{name}: one blob");
    }
}
