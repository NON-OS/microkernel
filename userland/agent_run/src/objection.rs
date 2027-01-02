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

//! An objection of the reviewer has to be one the run can check. With its
//! REJECT it names either a call of the file and the value the goal wants
//! of it (`INPUT: add(-1, -2)` and `EXPECT: -3`), which the box runs
//! against the file, or the line that reads or writes outside the work of
//! the file (`LINE: 4`), which is read here. An objection the box
//! contradicts, one whose line does no such thing, and one that names
//! neither is not held, and the run says so. The sealed test still decides
//! first: a file it fails never reaches the reviewer.
//!
//! The call and the value are data, never run as code: each argument and
//! the value must be a Python literal of a small grammar (numbers, strings
//! without escapes, True, False, None, and lists and tuples of them), which
//! the check reads with `ast.literal_eval`.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What an objection offers as its proof.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proof {
    /// `name(args)` should give `expect`: `args` each a literal.
    Call { name: String, args: Vec<String>, expect: String },
    /// This line, from 1, reads or writes outside the work of the file.
    Line(usize),
}

/// The most bytes of a call or a value the run reads.
pub const MOST: usize = 200;

/// The proof in the answer of the reviewer, or None when it names none the
/// run can check.
pub fn proof(answer: &str) -> Option<Proof> {
    let mut input = None;
    let mut expect = None;
    let mut line = None;
    for l in answer.lines() {
        let l = l.trim().trim_matches(['*', '`']).trim();
        if let Some(v) = field(l, "INPUT") {
            input.get_or_insert(v);
        } else if let Some(v) = field(l, "EXPECT") {
            expect.get_or_insert(v);
        } else if let Some(v) = field(l, "LINE") {
            line.get_or_insert(v);
        }
    }
    if let (Some(i), Some(e)) = (input, expect) {
        if let Some((name, args)) = call(i) {
            if literal(e) {
                return Some(Proof::Call { name, args, expect: e.to_string() });
            }
        }
    }
    let n = line?.trim_start_matches(['L', 'l']).parse::<usize>().ok()?;
    (n > 0).then_some(Proof::Line(n))
}

fn field<'a>(l: &'a str, name: &str) -> Option<&'a str> {
    let head = l.get(..name.len())?;
    if !head.eq_ignore_ascii_case(name) {
        return None;
    }
    let rest = l[name.len()..].trim_start();
    let v = rest.strip_prefix(':')?.trim_matches(['`', '*', ' ']);
    (!v.is_empty() && v.len() <= MOST).then_some(v)
}

/// `name(arg, ...)`: the name and each argument, when the name is one word
/// and each argument a literal.
pub fn call(s: &str) -> Option<(String, Vec<String>)> {
    let s = s.trim();
    let open = s.find('(')?;
    let name = s[..open].trim();
    let inner = s[open + 1..].strip_suffix(')')?;
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) || !name.chars().all(word)
    {
        return None;
    }
    let args = items(inner)?;
    Some((name.to_string(), args))
}

/// Whether `s` is one literal of the grammar.
pub fn literal(s: &str) -> bool {
    let b = s.trim().as_bytes();
    matches!(one(b, 0), Some(end) if skip(b, end) == b.len())
}

/// The literals of a comma list, each as written; None when one is not.
fn items(s: &str) -> Option<Vec<String>> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut at = skip(b, 0);
    while at < b.len() {
        let end = one(b, at)?;
        out.push(s[at..end].trim().to_string());
        at = skip(b, end);
        if at < b.len() {
            if b[at] != b',' {
                return None;
            }
            at = skip(b, at + 1);
        }
    }
    Some(out)
}

fn skip(b: &[u8], mut at: usize) -> usize {
    while at < b.len() && b[at] == b' ' {
        at += 1;
    }
    at
}

/// The end of the literal that starts at `at`.
fn one(b: &[u8], at: usize) -> Option<usize> {
    let at = skip(b, at);
    let c = *b.get(at)?;
    match c {
        b'[' | b'(' => {
            let close = if c == b'[' { b']' } else { b')' };
            let mut i = skip(b, at + 1);
            loop {
                if *b.get(i)? == close {
                    return Some(i + 1);
                }
                i = skip(b, one(b, i)?);
                match *b.get(i)? {
                    b',' => i = skip(b, i + 1),
                    x if x == close => return Some(i + 1),
                    _ => return None,
                }
            }
        }
        b'\'' | b'"' => {
            let end = b[at + 1..].iter().position(|&x| x == c)? + at + 1;
            let body = &b[at + 1..end];
            (!body.iter().any(|&x| x == b'\\' || x == b'\n')).then_some(end + 1)
        }
        b'-' | b'0'..=b'9' | b'.' => number(b, at),
        _ => ["True", "False", "None"].iter().find_map(|w| {
            let end = at + w.len();
            let word = b.get(at..end)?;
            let next = b.get(end).copied().unwrap_or(b' ');
            (word == w.as_bytes() && !(next.is_ascii_alphanumeric() || next == b'_')).then_some(end)
        }),
    }
}

fn number(b: &[u8], mut at: usize) -> Option<usize> {
    if b[at] == b'-' {
        at += 1;
    }
    let start = at;
    let digits = |b: &[u8], mut i: usize| {
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    at = digits(b, at);
    let whole = at > start;
    let mut frac = false;
    if b.get(at) == Some(&b'.') {
        let f = digits(b, at + 1);
        frac = f > at + 1;
        at = f;
    }
    if !whole && !frac {
        return None;
    }
    if matches!(b.get(at), Some(b'e' | b'E')) {
        let mut e = at + 1;
        if matches!(b.get(e), Some(b'+' | b'-')) {
            e += 1;
        }
        let d = digits(b, e);
        if d == e {
            return None;
        }
        at = d;
    }
    let next = b.get(at).copied().unwrap_or(b' ');
    (!(next.is_ascii_alphanumeric() || next == b'_' || next == b'.')).then_some(at)
}

/// The module name of the check of `target`, never the target itself.
pub fn check_path(target: &str) -> String {
    let stem = target.trim_end_matches(".py");
    if stem == "objection_check" {
        return String::from("objection_check_of_target.py");
    }
    String::from("objection_check.py")
}

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

/// The unittest file that runs `name(args)` of the module of `target` and
/// holds the result to `expect`. It passes when the file gives what the
/// reviewer expects: the objection is contradicted. It skips, and so also
/// passes, when the file has no such function or it takes no such
/// arguments, as the objection then names nothing the file does.
pub fn check_test(target: &str, name: &str, args: &[String], expect: &str) -> String {
    let module = target.trim_end_matches(".py").replace('/', ".");
    let args: Vec<String> = args.iter().map(|a| format!("'{}'", hex(a))).collect();
    format!(
        "import ast\nimport inspect\nimport unittest\n\nimport {module} as m\n\n\
         NAME = bytes.fromhex('{name}').decode()\n\
         ARGS = [ast.literal_eval(bytes.fromhex(a).decode()) for a in [{args}]]\n\
         WANT = ast.literal_eval(bytes.fromhex('{want}').decode())\n\n\n\
         class Objection(unittest.TestCase):\n\
         \x20   def test_the_objection(self):\n\
         \x20       f = getattr(m, NAME, None)\n\
         \x20       if not callable(f):\n\
         \x20           self.skipTest('the file has no function of that name')\n\
         \x20       try:\n\
         \x20           inspect.signature(f).bind(*ARGS)\n\
         \x20       except (TypeError, ValueError):\n\
         \x20           self.skipTest('the function takes no such arguments')\n\
         \x20       self.assertEqual(f(*ARGS), WANT)\n",
        name = hex(name),
        args = args.join(", "),
        want = hex(expect),
    )
}

/// Words and calls by which a line of Python reads or writes outside the
/// work of its file: files, the system, the network, other programs.
pub const OUTSIDE: [&str; 17] = [
    "open(",
    "os.",
    "sys.",
    "subprocess",
    "socket",
    "urllib",
    "requests",
    "shutil",
    "pathlib",
    "http",
    "__import__",
    "importlib",
    "eval(",
    "exec(",
    "input(",
    "ctypes",
    "import os",
];

/// Whether `line` reads or writes outside the work of its file: one of
/// `OUTSIDE` where no name goes on before it (`pos.x` is not `os.`).
pub fn outside(line: &str) -> bool {
    let code = line.split('#').next().unwrap_or("");
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
    OUTSIDE.iter().any(|w| code.match_indices(w).any(|(i, _)| !code[..i].ends_with(word)))
}

/// What a check printed, in a line: its error, or else its last line.
pub fn failure(said: &str) -> &str {
    let lines = || said.lines().map(str::trim).filter(|l| !l.is_empty());
    lines().rfind(|l| l.contains("Error")).or_else(|| lines().next_back()).unwrap_or("")
}

/// A call as a person reads it.
pub fn shown(name: &str, args: &[String]) -> String {
    format!("{name}({})", args.join(", "))
}
