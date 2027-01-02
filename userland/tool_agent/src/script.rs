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
    os.chmod(q, 0o444)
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

/// How a test of a language other than Python is built and counted in the
/// box, by the shell every image of the box has (BusyBox `sh`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Build {
    /// The command that builds `./t` from the files, with `{test}` and
    /// `{files}` in it.
    pub command: &'static str,
    /// What a line of a passing case and of a failing case starts with or
    /// matches, as `grep -c` patterns.
    pub pass: &'static str,
    pub fail: &'static str,
    /// Shell lines run in the folder of the run before the files are laid
    /// there; one that exits ends the box with no verdict, and says why
    /// first.
    pub before: &'static str,
}

/// Where the go image keeps the Go build cache of its standard library,
/// built by its own go when the image is built (`go_std.sh`): a Go test
/// build in the strict box reads it through links in /tmp, and compiles
/// only the files of the run there. Without it a test build writes some 62
/// MiB of cache, and the /tmp of the box holds 16.
pub const GO_STD: &str = "/usr/lib/go/nonos-std";

/// What the box prints when the go image carries no such cache.
pub const NO_GO_STD: &str = "[AGENT] the go image carries no prebuilt standard library";

/// The lines that make a Go test build fit the box: the cache of the
/// image linked into the folder of the run (a folder whose name starts
/// with a dot is no package to go), one job at a time, no vet, no cgo, no
/// network.
const GO_BEFORE: &str = "if [ ! -d /usr/lib/go/nonos-std ]; then \
    echo '[AGENT] the go image carries no prebuilt standard library'; exit 112; fi\n\
    mkdir -p .gocache .gotmp .gohome && cp -rs /usr/lib/go/nonos-std/. .gocache || exit 113\n\
    export GOCACHE=\"$D/.gocache\" GOTMPDIR=\"$D/.gotmp\" HOME=\"$D/.gohome\" \
    GOPATH=\"$D/.gohome/go\" GOFLAGS='-vet=off -p=1' CGO_ENABLED=0 GOTOOLCHAIN=local \
    GOENV=off GOTELEMETRY=off GOPROXY=off\n";

/// How `lang` builds and counts the test `test_path`: a program (a Rust
/// or C file named main, `Lang::program`) is built as `./prog` with the
/// files beside it first, and its test, which runs it, on its own.
pub fn build_for(lang: agent_run::Lang, test_path: &str) -> Option<Build> {
    let program = lang.test(agent_run::lang::PROGRAM) == test_path;
    match (lang, program) {
        (agent_run::Lang::Rust, true) => Some(Build {
            command: "rustc --edition 2021 -C opt-level=0 -C debuginfo=0 -C strip=symbols \
                      -C linker=gcc -o prog main.rs && rustc --edition 2021 --test \
                      -C opt-level=0 -C debuginfo=0 -C strip=symbols -C linker=gcc -o t {test}",
            ..build_of(lang)?
        }),
        (agent_run::Lang::C, true) => Some(Build {
            command: "gcc -O0 -std=c11 -o prog {files} && gcc -O0 -std=c11 -o t {test}",
            ..build_of(lang)?
        }),
        _ => build_of(lang),
    }
}

/// How `lang` builds and counts: None for Python, which has its own
/// driver.
pub fn build_of(lang: agent_run::Lang) -> Option<Build> {
    match lang {
        agent_run::Lang::Rust => Some(Build {
            command: "rustc --edition 2021 --test -C opt-level=0 -C debuginfo=0 \
                      -C strip=symbols -C linker=gcc -o t {test}",
            pass: r"^test .* \.\.\. ok$",
            fail: r"^test .* \.\.\. FAILED$",
            before: "",
        }),
        agent_run::Lang::C => Some(Build {
            command: "gcc -O0 -std=c11 -o t {test} {files}",
            pass: "^ok ",
            fail: "^not ok ",
            before: "",
        }),
        agent_run::Lang::Go => Some(Build {
            command: "printf 'module agent\\n\\ngo 1.21\\n' > go.mod && go test -c -o t.bin . \
                      && printf '#!/bin/sh\\nexec ./t.bin -test.v\\n' > t && chmod +x t",
            pass: "^--- PASS: ",
            fail: "^--- FAIL: ",
            before: GO_BEFORE,
        }),
        agent_run::Lang::Python => None,
    }
}

/// `s` in single quotes for the shell.
fn quoted(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// The shell lines that write `text` to `path` byte for byte: its whole
/// lines through a here-document whose end word the text cannot hold, and
/// a last line with no newline after it by printf.
fn write_file(path: &str, text: &str, word: &str) -> String {
    let (whole, last) = match text.rfind('\n') {
        Some(i) => (&text[..=i], &text[i + 1..]),
        None => ("", text),
    };
    let mut end = format!("AGENT_EOF_{word}");
    while whole.lines().any(|l| l == end) {
        end.push('_');
    }
    let mut out = format!("cat > {} <<'{end}'\n{whole}{end}\n", quoted(path));
    if !last.is_empty() {
        out.push_str(&format!("printf '%s' {} >> {}\n", quoted(last), quoted(path)));
    }
    // What the box lays it reads and never writes: a file shipped by an
    // earlier task beside the file of this one, the file, and the test.
    out.push_str(&format!("chmod 444 {}\n", quoted(path)));
    out
}

/// The shell script that lays the files and the test in /tmp/agent,
/// builds the test with `build`, runs it, reprints what both printed with
/// `| ` before each line, and prints one verdict line as `driver` does. A
/// build that fails counts as a failed test when `build_fails` is set (the
/// sealed test) and as no test at all when not (the check of an objection,
/// which then names nothing the file does).
pub fn driver_sh(
    build: Build,
    files: &[(String, Vec<u8>)],
    test_path: &str,
    test_text: &str,
    word: &str,
    build_fails: bool,
) -> String {
    driver_sh_in(DIR, build, files, (test_path, test_text), word, build_fails)
}

/// `driver_sh`, laying the files in `dir`.
pub fn driver_sh_in(
    dir: &str,
    build: Build,
    files: &[(String, Vec<u8>)],
    test: (&str, &str),
    word: &str,
    build_fails: bool,
) -> String {
    let (test_path, test_text) = test;
    let mut laid = String::new();
    let mut names = Vec::new();
    for (path, bytes) in files {
        laid.push_str(&write_file(path, &String::from_utf8_lossy(bytes), word));
        // A file the test includes is built with it, not beside it.
        if path.ends_with(".c") && !test_text.contains(&format!("#include \"{path}\"")) {
            names.push(quoted(path));
        }
    }
    laid.push_str(&write_file(test_path, test_text, word));
    let command =
        build.command.replace("{test}", &quoted(test_path)).replace("{files}", &names.join(" "));
    let failed_build = if build_fails { 1 } else { 0 };
    format!(
        "D={dir}\nrm -rf \"$D\"\nmkdir -p \"$D\" && cd \"$D\" || exit 111\n{before}{laid}\
         out=$({command} 2>&1)\nb=$?\n\
         printf '%s\\n' \"$out\" | while IFS= read -r l; do printf '| %s\\n' \"$l\"; done\n\
         if [ $b -ne 0 ]; then\n  passed=0\n  failed={failed_build}\n  r=$b\nelse\n\
         \x20 ./t > run.out 2>&1\n  r=$?\n\
         \x20 while IFS= read -r l; do printf '| %s\\n' \"$l\"; done < run.out\n\
         \x20 passed=$(grep -c {pass} run.out)\n  failed=$(grep -c {fail} run.out)\n\
         \x20 if [ $r -ne 0 ] && [ $failed -eq 0 ]; then failed=1; fi\n\
         \x20 if [ $r -eq 0 ] && [ $passed -eq 0 ]; then failed=1; fi\nfi\n\
         digest=$(sha256sum {test} | cut -d ' ' -f 1)\n\
         echo \"{TAG} {word} passed=$passed failed=$failed sealed=$digest exit=$r\"\n",
        before = build.before,
        dir = quoted(dir),
        pass = quoted(build.pass),
        fail = quoted(build.fail),
        test = quoted(test_path),
    )
}
