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

//! Test files in a compiled language, and those of Python, are built in the box
//! before they run, and the build is a result of its own: whether it built,
//! how long it took, and what it built from what.

use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

/// One build of a test file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Build {
    /// The language built: "c", "python" or "rust".
    pub target: &'static str,
    pub ok: bool,
    /// How long the compiler ran, in the box.
    pub ms: u32,
    /// The SHA-256 of what it built those of (Python: the marshalled code), or
    /// zeros when it built nothing.
    pub artifact: [u8; 32],
    /// The SHA-256 of the source it built.
    pub source: [u8; 32],
}

/// The language the test file at `path` is built as, if it is built.
pub fn target(path: &str) -> Option<&'static str> {
    match path.rsplit_once('.').map(|(_, e)| e)? {
        "c" => Some("c"),
        "rs" => Some("rust"),
        "py" => Some("python"),
        _ => None,
    }
}

/// The compiler for Rust: `rustc` in the first toolchain the run names
/// that has one, which the box binds at its own path, else the one the
/// box PATH finds.
pub fn rustc(tools: &[PathBuf]) -> String {
    tools
        .iter()
        .map(|t| t.join("bin/rustc"))
        .find(|c| c.is_file())
        .map_or_else(|| "rustc".into(), |c| c.display().to_string())
}

/// A tag the programs of the box cannot guess, so that no line they print can
/// pass for those of the build.
pub fn tag() -> std::io::Result<String> {
    let mut b = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut b)?;
    Ok(format!("build-{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>()))
}

/// The build `target` reported in `output` under `tag`, and the output
/// without the lines of the tag. None when no such line was kept: the box failed
/// before the build, or a test that ran out of time printed past it.
pub fn split(output: &str, tag: &str, target: &'static str) -> (Option<Build>, String) {
    let mut found = None;
    let mut rest = String::with_capacity(output.len());
    for line in output.split_inclusive('\n') {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.first() != Some(&tag) {
            rest.push_str(line);
        } else if found.is_none() && fields.len() == 5 {
            found = Some(Build {
                target,
                ok: fields[1] == "0",
                ms: fields[2].parse().unwrap_or(u32::MAX),
                source: unhex(fields[3]),
                artifact: unhex(fields[4]),
            });
        }
    }
    (found, rest)
}

/// A SHA-256 written in hex, or zeros for anything else.
fn unhex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    if s.len() != 64 {
        return out;
    }
    for (i, o) in out.iter_mut().enumerate() {
        match u8::from_str_radix(s.get(2 * i..2 * i + 2).unwrap_or(""), 16) {
            Ok(v) => *o = v,
            Err(_) => return [0; 32],
        }
    }
    out
}
