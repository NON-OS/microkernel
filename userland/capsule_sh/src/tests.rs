// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What sh writes and the status it ends with, for the lines popen and
//! system hand it.

use super::run::script;
use nonos_shell::host::{Host, Mem, Proc};
use nonos_shell::out::ShellOut;

#[derive(Default)]
struct Lines(Vec<String>);

impl ShellOut for Lines {
    fn writeln(&mut self, line: &[u8]) {
        self.0.push(String::from_utf8_lossy(line).into_owned());
    }
}

struct Input(Vec<&'static str>);

impl Host for Input {
    fn random(&mut self, _: &mut [u8]) -> bool {
        false
    }
    fn wall_ms(&mut self) -> Option<u64> {
        None
    }
    fn uptime_ms(&mut self) -> Option<u64> {
        None
    }
    fn mem(&mut self) -> Option<Mem> {
        None
    }
    fn procs(&mut self) -> Option<Vec<Proc>> {
        None
    }
    fn read_file(&mut self, _: &[u8], _: usize) -> Option<Vec<u8>> {
        None
    }
    fn read_line(&mut self) -> Option<Vec<u8>> {
        (!self.0.is_empty()).then(|| self.0.remove(0).as_bytes().to_vec())
    }
}

fn sh(cmd: &str, input: Vec<&'static str>) -> (i32, Vec<String>) {
    let mut out = Lines::default();
    let code = script(cmd.as_bytes(), &mut out, &mut Input(input));
    (code, out.0)
}

#[test]
fn popen_reads_hello() {
    assert_eq!(sh("echo hello", vec![]), (0, vec!["hello".into()]));
}

#[test]
fn the_status_is_the_last_commands_or_exits() {
    assert_eq!(sh("false", vec![]).0, 1);
    assert_eq!(sh("false; true", vec![]).0, 0);
    assert_eq!(sh("exit 3; echo no", vec![]), (3, vec![]));
    assert_eq!(sh("nosuch", vec![]).0, 127);
}

#[test]
fn read_takes_what_popen_writes() {
    let (code, out) = sh(r#"read a; test "x$a" = xhello && echo same"#, vec!["hello"]);
    assert_eq!((code, out), (0, vec!["same".into()]));
}

#[test]
fn lines_run_in_one_session() {
    assert_eq!(sh("a=1\necho $a\n\nexit 4\necho no", vec![]), (4, vec!["1".into()]));
}

/// sh lists a real directory for a wildcard, hidden names and quoted words
/// kept out, and a `for` list expanded the same way.
#[test]
fn a_wildcard_lists_the_directory() {
    let dir = std::env::temp_dir().join(format!("sh_glob_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("sub")).expect("made");
    for name in ["b.rs", "a.rs", ".h.rs", "c.txt", "sub/d.rs"] {
        std::fs::write(dir.join(name), b"").expect("written");
    }
    let at = dir.to_str().expect("utf-8");
    let mut out = Lines::default();
    let cmd = format!("echo {at}/*.rs '{at}/*.rs'; for f in {at}/*/*.rs; do echo $f; done");
    let code = script(cmd.as_bytes(), &mut out, &mut crate::host::Std);
    std::fs::remove_dir_all(&dir).expect("removed");
    let listed = format!("{at}/a.rs {at}/b.rs {at}/*.rs");
    assert_eq!((code, out.0), (0, vec![listed, format!("{at}/sub/d.rs")]));
}
