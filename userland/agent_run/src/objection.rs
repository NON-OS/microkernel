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
//! A call that gives another value than the reviewer expects, of a file
//! the sealed test passed, is a question and not a verdict: the reviewer
//! may expect the wrong value. The run says the call, what the file gives
//! and what the reviewer expects, and the person says which is right
//! (`Held::Asks`). A run with nobody to ask ships nothing on it.
//!
//! The call and the value are data, never run as code: each argument and
//! the value must be a Python literal of a small grammar (numbers, strings
//! without escapes, True, False, None, and lists and tuples of them), which
//! the check reads with `ast.literal_eval`.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::lang::Lang;
use crate::log::Log;
use crate::ports::TestBox;
use crate::show::{Role, Show};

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
         \x20       try:\n\
         \x20           got = f(*ARGS)\n\
         \x20       except Exception as e:\n\
         \x20           print('{GOT}raised ' + type(e).__name__, flush=True)\n\
         \x20           raise\n\
         \x20       print('{GOT}' + repr(got), flush=True)\n\
         \x20       self.assertEqual(got, WANT)\n",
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

/// The literals an objection may name in `lang`, in words for the reviewer.
pub fn literals(lang: Lang) -> &'static str {
    match lang {
        Lang::Python => "numbers, strings, True, False, None, lists and tuples",
        Lang::Rust | Lang::C | Lang::Go => "numbers, strings in double quotes, true and false",
    }
}

/// A literal as `lang` writes it, when it is a number, a string or a truth
/// value; None for a list, a tuple, None, or a string `lang` cannot hold.
fn scalar(s: &str, lang: Lang) -> Option<String> {
    let s = s.trim();
    let b = s.as_bytes();
    match *b.first()? {
        b'-' | b'.' | b'0'..=b'9' => (number(b, 0)? == b.len()).then(|| s.to_string()),
        q @ (b'\'' | b'"') => {
            let body = s.get(1..s.len().checked_sub(1)?)?;
            let closed = s.len() >= 2 && b[b.len() - 1] == q;
            let plain = !body.contains(['"', '\'', '\\', '\n']);
            (closed && plain).then(|| format!("\"{body}\""))
        }
        _ => match (s, lang) {
            ("True" | "true", Lang::C) => Some(String::from("1")),
            ("False" | "false", Lang::C) => Some(String::from("0")),
            ("True" | "true", _) => Some(String::from("true")),
            ("False" | "false", _) => Some(String::from("false")),
            _ => None,
        },
    }
}

/// The C that prints the value a call gave, by its type, after `got: `.
const C_GOT: &str =
    "static void got_s(const char *v) { printf(\"got: \\\"%s\\\"\\n\", v ? v : \"(null)\"); }
static void got_f(double v) { printf(\"got: %g\\n\", v); }
static void got_l(long long v) { printf(\"got: %lld\\n\", v); }
static void got_u(unsigned long long v) { printf(\"got: %llu\\n\", v); }
#define GOT(x) _Generic((x), char *: got_s, const char *: got_s, float: got_f, double: got_f, \\
    unsigned: got_u, unsigned long: got_u, unsigned long long: got_u, default: got_l)(x)
";

/// The test file, path and text, that holds `name(args)` of `target` to
/// `expect` in `lang`; None when the call cannot be written there (a list
/// or None outside Python).
pub fn check_of(
    lang: Lang,
    target: &str,
    name: &str,
    args: &[String],
    expect: &str,
) -> Option<(String, String)> {
    let stem = lang.stem(target)?;
    let path = |ext: &str| {
        let p = check_path(&format!("{stem}.py"));
        format!("{}.{ext}", p.trim_end_matches(".py"))
    };
    match lang {
        Lang::Python => Some((check_path(target), check_test(target, name, args, expect))),
        Lang::Rust => {
            let args: Option<Vec<String>> = args.iter().map(|a| scalar(a, lang)).collect();
            let (args, want) = (args?.join(", "), scalar(expect, lang)?);
            let text = format!(
                "#[path = \"{stem}.rs\"]\nmod {stem};\n\n#[test]\nfn the_objection() {{\n    \
                 let got = {stem}::{name}({args});\n    println!(\"{GOT}{{:?}}\", got);\n    \
                 assert_eq!(got, {want});\n}}\n"
            );
            Some((path("rs"), text))
        }
        Lang::C => {
            let args: Option<Vec<String>> = args.iter().map(|a| scalar(a, lang)).collect();
            let (args, want) = (args?.join(", "), scalar(expect, lang)?);
            let holds = if want.starts_with('"') {
                format!("got != 0 && strcmp(got, {want}) == 0")
            } else {
                format!("got == {want}")
            };
            let text = format!(
                "#include <stdio.h>\n#include <string.h>\n#define main main_of_the_program\n\
                 #include \"{stem}.c\"\n#undef main\n\n{C_GOT}\n\
                 int main(void)\n{{\n    __typeof__({name}({args})) got = {name}({args});\n    \
                 GOT(got);\n    int ok = ({holds});\n    \
                 printf(ok ? \"ok objection\\n\" : \"not ok objection\\n\");\n    \
                 return ok ? 0 : 1;\n}}\n"
            );
            Some((path("c"), text))
        }
        Lang::Go => {
            let args: Option<Vec<String>> = args.iter().map(|a| scalar(a, lang)).collect();
            let (args, want) = (args?.join(", "), scalar(expect, lang)?);
            // The sealed test of a Go file is in its package (lang.rs), and
            // so is this; the constant takes the type of the value.
            let text = format!(
                "package {stem}\n\nimport (\n\t\"fmt\"\n\t\"testing\"\n)\n\n\
                 func TestTheObjection(t *testing.T) {{\n\tgot := {name}({args})\n\t\
                 fmt.Printf(\"{GOT}%#v\\n\", got)\n\tif got != {want} {{\n\t\t\
                 t.Fatalf(\"%#v != %#v\", got, {want})\n\t}}\n}}\n"
            );
            Some((format!("{}_test.go", path("go").trim_end_matches(".go")), text))
        }
    }
}

/// Packages by which a line of Go reads or writes outside the work of its
/// file.
pub const OUTSIDE_GO: [&str; 8] =
    ["os.", "net.", "http.", "exec.", "syscall.", "ioutil.", "unsafe.", "filepath."];

/// Words and calls by which a line of Rust or C reads or writes outside
/// the work of its file.
pub const OUTSIDE_RUST: [&str; 9] = [
    "std::fs",
    "std::net",
    "std::process",
    "std::env",
    "File::",
    "Command::",
    "TcpStream",
    "UdpSocket",
    "unsafe",
];
pub const OUTSIDE_C: [&str; 14] = [
    "fopen", "open(", "system(", "popen", "socket(", "getenv", "execv", "execl", "fork(",
    "remove(", "unlink(", "rename(", "freopen", "syscall(",
];

/// `outside`, for a line of `lang`.
pub fn outside_in(lang: Lang, line: &str) -> bool {
    let words: &[&str] = match lang {
        Lang::Python => return outside(line),
        Lang::Rust => &OUTSIDE_RUST,
        Lang::Go => &OUTSIDE_GO,
        Lang::C => &OUTSIDE_C,
    };
    let code = line.split("//").next().unwrap_or("");
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    words.iter().any(|w| code.match_indices(w).any(|(i, _)| !code[..i].ends_with(word)))
}

/// What the reviewer said of a file: the reason of its REJECT and the
/// whole answer, where the proof is.
#[derive(Debug, Clone, Copy)]
pub struct Said<'a> {
    pub why: &'a str,
    pub answer: &'a str,
}

/// A call of the file that gave another value than the reviewer expects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// The call, as a person reads it.
    pub call: String,
    /// What the file gave, as the box printed it.
    pub got: String,
    /// What the reviewer expects.
    pub expect: String,
    /// The reason of the objection with its proof, which the coder is told
    /// when the person says the reviewer is right.
    pub why: String,
}

/// What an objection of the reviewer comes to once the run has tried it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// Not held: the file goes on as if the reviewer approved it.
    Not,
    /// It stands on this reason, with its proof.
    Stands(String),
    /// Which value is right is for the person to say.
    Asks(Question),
}

/// The line a check prints with the value the call gave.
pub const GOT: &str = "got: ";

/// What the call gave, from what the check printed: its last `got: ` line;
/// else the error it ended with.
pub fn got(said: &str) -> String {
    let lines = || said.lines().map(str::trim);
    match lines().rev().find_map(|l| l.strip_prefix(GOT)) {
        Some(v) => v.trim().to_string(),
        None => format!("no value; it ended with: {}", failure(said)),
    }
}

/// What an objection of the reviewer to `text`, the file `target` of
/// `lang`, comes to, said on `show`. A check the box runs is kept in `log`
/// at its time, when there is a log.
pub fn hold(
    lang: Lang,
    target: &str,
    said: Said<'_>,
    text: &str,
    tbox: &mut dyn TestBox,
    show: &mut dyn Show,
    log: Option<(&mut Log, u64)>,
) -> Held {
    hold_beside(lang, target, said, (text, &[]), tbox, show, log)
}

/// `hold`, with the files laid beside `text` in the box of its check: the
/// file shipped by the task it uses, read-only.
pub fn hold_beside(
    lang: Lang,
    target: &str,
    said: Said<'_>,
    (text, beside): (&str, &[(String, Vec<u8>)]),
    tbox: &mut dyn TestBox,
    show: &mut dyn Show,
    mut log: Option<(&mut Log, u64)>,
) -> Held {
    let Said { why, answer } = said;
    let not_held = |show: &mut dyn Show, because: String| {
        show.line(Role::Run, &format!("{because}, so the objection is not held"));
        Held::Not
    };
    match proof(answer) {
        None => not_held(
            show,
            String::from("the reviewer named no input and no line to check its objection by"),
        ),
        Some(Proof::Line(n)) => match text.lines().nth(n - 1) {
            Some(l) if outside_in(lang, l) => {
                Held::Stands(format!("{why} (line {n}: {})", l.trim()))
            }
            Some(l) => not_held(
                show,
                format!("line {n} ({}) reads and writes nothing outside the file", l.trim()),
            ),
            None => not_held(show, format!("the file has no line {n}")),
        },
        Some(Proof::Call { name, args, expect }) => {
            let call = shown(&name, &args);
            let Some((path, test)) = check_of(lang, target, &name, &args, &expect) else {
                let lang = lang.name();
                return not_held(show, format!("the run cannot write the call {call} in {lang}"));
            };
            show.line(
                Role::Tester,
                &format!("runs {call} in the box; the reviewer expects {expect}"),
            );
            let mut files = beside.to_vec();
            files.push((target.to_string(), text.as_bytes().to_vec()));
            match tbox.check(&files, (&path, &test)) {
                Ok(v) => {
                    if let Some((l, t)) = log.as_mut() {
                        l.checked(*t, &v, &path);
                    }
                    let title = format!("{call}: {} passed, {} failed", v.passed, v.failed);
                    show.block(Role::Tester, &title, &v.said);
                    if v.sealed_digest != nonos_hash::sha256(test.as_bytes()) {
                        show.line(Role::Run, "the box ran another check; the objection stands");
                        return Held::Stands(why.to_string());
                    }
                    if v.failed == 0 && v.passed == 0 {
                        return not_held(
                            show,
                            format!("the call {call} does not build against the file"),
                        );
                    }
                    if v.failed == 0 && v.passed > 0 {
                        return if v.said.contains("skipped") {
                            not_held(show, format!("the file makes no call {call}"))
                        } else {
                            not_held(
                                show,
                                format!(
                                    "the box ran {call} and got {expect}, as the reviewer expects"
                                ),
                            )
                        };
                    }
                    let box_said = failure(&v.said);
                    let got = got(&v.said);
                    show.line(
                        Role::Run,
                        &format!(
                            "the file gives {got} for {call} and the reviewer expects {expect}; \
                             the person says which is right"
                        ),
                    );
                    let why =
                        format!("{why} ({call} should give {expect}; the box said: {box_said})");
                    Held::Asks(Question { call, got, expect, why })
                }
                Err(end) if !end.started => {
                    show.line(
                        Role::Run,
                        &format!("the objection could not be checked ({}); it stands", end.why),
                    );
                    Held::Stands(why.to_string())
                }
                Err(end) => {
                    if let Some((l, t)) = log.as_mut() {
                        l.box_ended(*t, &end);
                    }
                    Held::Stands(format!("{why} ({call} did not finish in the box: {})", end.why))
                }
            }
        }
    }
}
