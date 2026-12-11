// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Children: the std suite, a full round trip, and a busy endpoint.

use std::io::Write;
use std::process::{Command, Stdio};

use super::run::SELF;

/// The upstream std test suite, when the store carries it (a development
/// image does): the libtest output reaches serial through the stdout of this
/// process, which an inherited child stream is copied to.
pub(super) fn std_tests() {
    if std::fs::metadata("/capsules/std_tests.elf").is_err() {
        return;
    }
    println!("NONOS std tests START");
    // The suite runs with the PATH a shell gives a program: the program
    // directory of the store, which a bare name also falls back to.
    match Command::new("std_tests").arg("--test-threads=1").env("PATH", "/capsules").status() {
        Ok(status) => println!("NONOS std tests DONE: {status}"),
        Err(e) => println!("NONOS std tests DONE: not started: {e}"),
    }
}

/// argv (an empty argument kept), cwd, a new and an inherited variable,
/// piped stdin with end of input, piped stdout, and the exit code.
pub(super) fn roundtrip() -> Result<String, String> {
    let mut child = Command::new(SELF)
        .args(["child", "a b", ""])
        .env("NONOS_PROOF", "42")
        .current_dir("/tmp/spawn_proof")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    let pid = child.id();
    let mut stdin = child.stdin.take().ok_or("no stdin pipe")?;
    stdin.write_all(b"hello nonos\n").map_err(|e| format!("stdin write: {e}"))?;
    drop(stdin);
    let out = child.wait_with_output().map_err(|e| format!("wait: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let want = [
        r#"child argv=["a b", ""]"#,
        "child cwd=/tmp/spawn_proof",
        "child env NONOS_PROOF=42",
        "child env INHERITED=from-parent",
        "child stdin=HELLO NONOS",
        "child mspn=-1",
        "child mcld=-1",
    ];
    for line in want {
        if !text.lines().any(|l| l == line) {
            return Err(format!("missing {line:?} in {text:?}"));
        }
    }
    if out.status.code() != Some(crate::child::EXIT) {
        return Err(format!("exit {:?}, expected {}", out.status.code(), crate::child::EXIT));
    }
    Ok(format!(
        "pid {pid}: argv, cwd, env, stdin to EOF, stdout, exit 7; child refused MSPN and MCLD"
    ))
}

/// The manifest declares two endpoint pairs: this process holds one, a
/// running child the other, so a third copy must be refused as busy.
pub(super) fn busy() -> Result<String, String> {
    let held =
        || Command::new(SELF).arg("child").stdin(Stdio::piped()).stdout(Stdio::null()).spawn();
    let mut first = held().map_err(|e| format!("first spawn: {e}"))?;
    let mut second = held().map_err(|e| format!("second spawn: {e}"))?;
    let third = Command::new(SELF).arg("child").spawn();
    drop(first.stdin.take());
    drop(second.stdin.take());
    let status = first.wait().map_err(|e| format!("wait: {e}"))?;
    let _ = second.wait();
    match third {
        Err(e) if e.kind() == std::io::ErrorKind::ResourceBusy => {
            Ok(format!("fourth copy refused ({e}); first exited {status}"))
        }
        Err(e) => Err(format!("fourth copy refused with {e:?}, expected busy")),
        Ok(mut c) => {
            let _ = c.kill();
            Err("a fourth copy started with every endpoint pair live".into())
        }
    }
}
