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
//! The agents' command line parses; what tide-serve does not take is
//! refused by name.

use crate::args::{parse, Args};

fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

#[test]
fn the_agents_command_line() {
    let a = parse(&words("-m /m/x.gguf --host 127.0.0.1 --port 8131 -t 6 -c 8192 -np 1")).unwrap();
    let want = Args {
        model: "/m/x.gguf".into(),
        host: "127.0.0.1".into(),
        port: 8131,
        threads: 6,
        context: 8192,
        streamed: None,
        parallel: 1,
        records: None,
    };
    assert_eq!(a, want);
    let b = parse(&words("-m x -np 16 --records /tmp/r")).unwrap();
    assert_eq!((b.parallel, b.records), (16, Some("/tmp/r".into())));
    for bad in ["-m x -np 0", "-m x -np 65", "-m x --records"] {
        assert!(parse(&words(bad)).is_err(), "{bad}");
    }
    assert_eq!(parse(&words("-m x --streamed")).unwrap().streamed, Some(true));
    assert_eq!(parse(&words("-m x --resident")).unwrap().streamed, Some(false));
}

#[test]
fn refusals() {
    for bad in [
        "",
        "-m",
        "-m x -np 2x",
        "-m x --lora a.gguf",
        "-m x --port 70000",
        "-m x -t many",
        "-m x --flash",
    ] {
        assert!(parse(&words(bad)).is_err(), "{bad:?}");
    }
}
