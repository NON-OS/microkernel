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

//! What the box runs: one Python script, handed to `python3 -` on its input,
//! that lays the files written and the sealed test in /tmp/agent, runs the
//! sealed test with unittest in a child process, prints what the child
//! printed with `| ` before each line, and then one verdict line of its own.
//!
//! The verdict line starts with the tag and a word drawn for this run. The
//! code under test runs in the child, whose output is reprinted behind `| `,
//! so no line it prints can be taken for the verdict. The digest in the
//! verdict is that of the sealed test file as it stood after the run.

/// The first word of the verdict line.
pub const TAG: &str = "AGENT-VERDICT";

/// Where the box lays the files.
pub const DIR: &str = "/tmp/agent";

/// The most lines of what the test printed the next ask is told.
pub const SAID_LINES: usize = 40;
/// The most bytes of them.
pub const SAID_BYTES: usize = 4000;

/// `b` as a Python bytes literal: printable ASCII as it is, all else escaped.
pub fn py_bytes(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() + 3);
    s.push_str("b'");
    for &c in b {
        match c {
            b'\\' => s.push_str("\\\\"),
            b'\'' => s.push_str("\\'"),
            b'\n' => s.push_str("\\n"),
            0x20..=0x7e => s.push(c as char),
            _ => s.push_str(&format!("\\x{c:02x}")),
        }
    }
    s.push('\'');
    s
}

/// The script for the files written so far and the sealed test, with the word
/// of this run in its verdict line.
pub fn driver(
    files: &[(String, Vec<u8>)],
    sealed_path: &str,
    sealed_text: &str,
    word: &str,
) -> String {
    driver_in(DIR, files, sealed_path, sealed_text, word)
}

/// `driver`, laying the files in `dir`.
pub fn driver_in(
    dir: &str,
    files: &[(String, Vec<u8>)],
    sealed_path: &str,
    sealed_text: &str,
    word: &str,
) -> String {
    let mut laid = String::new();
    for (path, bytes) in files {
        laid.push_str(&format!("    ({}, {}),\n", py_bytes(path.as_bytes()), py_bytes(bytes)));
    }
    laid.push_str(&format!(
        "    ({}, {}),\n",
        py_bytes(sealed_path.as_bytes()),
        py_bytes(sealed_text.as_bytes())
    ));
    let module = sealed_path.trim_end_matches(".py").replace('/', ".");
    format!(
        r#"import hashlib, os, re, subprocess, sys
D = {dir}
FILES = [
{laid}]
for p, b in FILES:
    q = os.path.join(D, p)
    os.makedirs(os.path.dirname(q), exist_ok=True)
    with open(q, 'wb') as f:
        f.write(b)
r = subprocess.run([sys.executable or 'python3', '-m', 'unittest', '-v', {module}],
                   cwd=D, stdin=subprocess.DEVNULL, capture_output=True)
for line in (r.stdout + r.stderr).decode('utf-8', 'replace').splitlines():
    print('| ' + line)
err = r.stderr.decode('utf-8', 'replace')
m = re.search(r'^Ran (\d+) tests? in', err, re.M)
ran = int(m.group(1)) if m else 0
f = re.search(r'^FAILED \((.*)\)$', err, re.M)
bad = 0
if f:
    for part in f.group(1).split(','):
        k, _, v = part.strip().partition('=')
        if k in ('failures', 'errors', 'unexpected successes') and v.isdigit():
            bad += int(v)
ok = r.returncode == 0 and ran > 0 and f is None and re.search(r'^OK', err, re.M) is not None
if not ok and bad == 0:
    bad = max(1, ran)
passed = ran if ok else max(0, ran - bad)
with open(os.path.join(D, {sealed}), 'rb') as s:
    digest = hashlib.sha256(s.read()).hexdigest()
sys.stdout.flush()
print('{tag} {word} passed=%d failed=%d sealed=%s exit=%d' % (passed, bad, digest, r.returncode))
"#,
        dir = py_bytes(dir.as_bytes()),
        module = py_bytes(module.as_bytes()) + ".decode()",
        sealed = py_bytes(sealed_path.as_bytes()),
        tag = TAG,
    )
}

/// The verdict the script printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub passed: u32,
    pub failed: u32,
    pub sealed: [u8; 32],
    /// The last lines the test printed, without the `| ` before them.
    pub said: String,
}

/// The verdict in `output` for the word of this run, or why there is none.
pub fn verdict(output: &[u8], word: &str) -> Result<Verdict, &'static str> {
    let text = String::from_utf8_lossy(output);
    let head = format!("{TAG} {word} ");
    let line = text
        .lines()
        .rev()
        .find(|l| l.starts_with(&head))
        .ok_or("the box printed no verdict of this run")?;
    let mut passed = None;
    let mut failed = None;
    let mut sealed = None;
    for field in line[head.len()..].split_whitespace() {
        let (k, v) = field.split_once('=').ok_or("the verdict line does not read")?;
        match k {
            "passed" => passed = v.parse::<u32>().ok(),
            "failed" => failed = v.parse::<u32>().ok(),
            "sealed" => sealed = hex32(v),
            _ => {}
        }
    }
    let (Some(passed), Some(failed), Some(sealed)) = (passed, failed, sealed) else {
        return Err("the verdict line does not read");
    };
    Ok(Verdict { passed, failed, sealed, said: said(&text) })
}

/// The last lines the test printed, its `| ` taken off, within the limits:
/// the end is kept, since a failure is said last.
pub fn said(text: &str) -> String {
    let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("| ")).collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut size = 0;
    for l in lines.iter().rev().take(SAID_LINES) {
        if size + l.len() + 1 > SAID_BYTES {
            break;
        }
        size += l.len() + 1;
        kept.push(l);
    }
    kept.reverse();
    kept.iter().map(|l| format!("{l}\n")).collect()
}

fn hex32(s: &str) -> Option<[u8; 32]> {
    tide_engine::catalogue::hex32(s)
}
