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

//! `read NAME`: the next input line as NAME, failing at the end of input.

use crate::kit::{Lines, Script};
use nonos_shell::host::{Host, Mem, Proc};
use nonos_shell::session::Session;

/// A host whose input is these lines, and nothing else.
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

fn run(line: &str, input: Vec<&'static str>) -> Vec<String> {
    let mut out = Lines::default();
    Session::default().run_line(line.as_bytes(), &mut out, &mut Input(input));
    out.text()
}

#[test]
fn read_sets_each_line_in_turn_and_fails_at_the_end() {
    assert_eq!(run("read a; read b; echo $b $a", vec!["one", "two"]), ["two one"]);
    assert_eq!(run(r#"read a; test "x$a" = xhello && echo same"#, vec!["hello"]), ["same"]);
    assert_eq!(run("a=kept; read a; echo $? $a", vec![]), ["1 kept"]);
}

#[test]
fn a_host_with_no_input_has_no_line() {
    let mut out = Lines::default();
    Session::default().run_line(b"read a || echo none", &mut out, &mut Script::default());
    assert_eq!(out.text(), ["none"]);
}

#[test]
fn read_takes_one_name() {
    assert_eq!(run("read; echo $?", vec!["x"]), ["usage: read NAME", "1"]);
    assert_eq!(run("read 1x", vec!["x"]), ["usage: read NAME"]);
}
