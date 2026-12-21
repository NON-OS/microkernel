// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The REPL against a stand-in for `wasm --repl`: the prompt on stdout,
//! answers and the refusal of MARK on stderr or, as on NONOS, on stdout, a
//! crash and a hang on request.

use std::time::Duration;

use crate::repl::Repl;

const STAND_IN: &str = r#"#!/bin/sh
PRELUDE
printf 'wasm3> '
while IFS= read -r line; do
  case "$line" in
    ":version") echo "Wasm3 stand-in" ;;
    ":load-hex "*) read -r hex; [ "$hex" = "0061736d01000000" ] || echo "Error: bad hex ()" >&2 ;;
    ":invoke add 1 2") printf 'Result: ' >&2; echo '3:i32' >&2 ;;
    ":invoke crash") exit 3 ;;
    ":invoke hang") sleep 30 ;;
    ":nonos-mark") echo "Error: no such command ()" >&2 ;;
    ":init") ;;
    *) echo "Error: function lookup failed ()" >&2 ;;
  esac
  printf 'wasm3> '
done
"#;

fn dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("wasm-spec-test-{}", std::process::id()))
}

/// The stand-in as `name`, its stderr redirected by `prelude` first.
fn stand_in(name: &str, prelude: &str) -> String {
    std::fs::create_dir_all(dir()).expect("dir");
    let path = dir().join(name);
    std::fs::write(&path, STAND_IN.replace("PRELUDE", prelude)).expect("write");
    let _ = std::process::Command::new("chmod").arg("+x").arg(&path).status();
    path.to_string_lossy().into_owned()
}

#[test]
fn commands_answered_crashes_and_hangs_recovered() {
    let mut r = Repl::new(&stand_in("wasm", ""), Duration::from_secs(2));
    assert_eq!(r.version().as_deref(), Ok("Wasm3 stand-in"));
    assert_eq!(r.init().as_deref(), Ok(""));
    assert_eq!(r.load(b"\0asm\x01\0\0\0").as_deref(), Ok(""));
    assert_eq!(r.invoke("add", &["1".into(), "2".into()]).as_deref(), Ok("Result: 3:i32"));
    assert_eq!(r.invoke("nope", &[]).as_deref(), Ok("Error: function lookup failed ()"));
    assert_eq!(r.invoke("crash", &[]), Err("Crashed"));
    assert_eq!(r.invoke("add", &["1".into(), "2".into()]).as_deref(), Ok("Result: 3:i32"));
    assert_eq!(r.invoke("hang", &[]), Err("Timeout"));
    assert_eq!(r.invoke("add", &["1".into(), "2".into()]).as_deref(), Ok("Result: 3:i32"));
    drop(r);
    let _ = std::fs::remove_file(dir().join("wasm"));
}

/// As a NONOS child: its stderr on its stdout, its own stderr pipe closed
/// before the first prompt.
#[test]
fn answers_read_with_stderr_on_stdout() {
    let mut r = Repl::new(&stand_in("wasm-merged", "exec 2>&1; sleep 0.5"), Duration::from_secs(2));
    assert_eq!(r.init().as_deref(), Ok(""));
    assert_eq!(r.invoke("add", &["1".into(), "2".into()]).as_deref(), Ok("Result: 3:i32"));
    assert_eq!(r.invoke("nope", &[]).as_deref(), Ok("Error: function lookup failed ()"));
    assert_eq!(r.invoke("crash", &[]), Err("Crashed"));
    assert_eq!(r.invoke("add", &["1".into(), "2".into()]).as_deref(), Ok("Result: 3:i32"));
    drop(r);
    let _ = std::fs::remove_file(dir().join("wasm-merged"));
}
