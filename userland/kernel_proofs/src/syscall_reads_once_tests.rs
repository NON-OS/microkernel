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

//! A system call reads each user value once. Another thread of the caller may
//! change the bytes while the call runs, so a call that read them twice could
//! check one value and act on another. Every read of user memory under
//! src/syscall goes through a usercopy reader, or a helper over one, into a
//! kernel buffer the call checks and uses; this holds no function to two
//! reads of the same pointer.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The readers of user memory, and the helpers over them.
const READS: [&str; 7] = [
    "copy_from_user",
    "read_user_value",
    "read_user_bytes",
    "read_array",
    "read_vec",
    "copied",
    "read::<",
];

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("read the kernel source tree") {
        let p = e.expect("a directory entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().and_then(|x| x.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

/// The text without its comments.
fn code(src: &str) -> String {
    let mut out = String::new();
    let mut in_block = false;
    for line in src.lines() {
        let mut l = line;
        if in_block {
            match l.find("*/") {
                Some(at) => {
                    l = &l[at + 2..];
                    in_block = false;
                }
                None => continue,
            }
        }
        if let Some(at) = l.find("/*") {
            in_block = !l[at..].contains("*/");
            l = &l[..at];
        }
        out.push_str(l.split("//").next().unwrap_or(""));
        out.push('\n');
    }
    out
}

/// The first argument of a call whose open parenthesis ends at `from`.
fn first_arg(s: &str, from: usize) -> String {
    let mut depth = 0i32;
    let mut end = s.len();
    for (i, c) in s[from..].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => {
                end = from + i;
                break;
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                end = from + i;
                break;
            }
            _ => {}
        }
    }
    s[from..end].split_whitespace().collect()
}

/// Each function of `src` that reads one user pointer more than once: its
/// name and the pointer.
fn double_reads(src: &str) -> Vec<(String, String)> {
    let s = code(src);
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(i) = s[at..].find("fn ") {
        let start = at + i;
        at = start + 3;
        let name: String =
            s[at..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let Some(open) = s[at..].find(['{', ';']).map(|o| at + o) else { break };
        if s.as_bytes()[open] == b';' {
            continue;
        }
        let mut depth = 1;
        let mut end = open + 1;
        for (j, c) in s[open + 1..].char_indices() {
            depth += match c {
                '{' => 1,
                '}' => -1,
                _ => 0,
            };
            if depth == 0 {
                end = open + 1 + j;
                break;
            }
        }
        let body = &s[open + 1..end];
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for r in READS {
            let mut k = 0;
            while let Some(j) = body[k..].find(r) {
                let hit = k + j;
                k = hit + r.len();
                let before = body[..hit].chars().next_back();
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                // Past any turbofish to the open parenthesis of the call.
                let rest = &body[k..];
                let skip = if r.ends_with('<') || rest.starts_with("::<") {
                    rest.find('(')
                } else {
                    rest.trim_start().starts_with('(').then(|| rest.find('(').unwrap())
                };
                let Some(open_arg) = skip else { continue };
                let arg = first_arg(body, k + open_arg + 1);
                if !arg.is_empty() {
                    *seen.entry(arg).or_default() += 1;
                }
            }
        }
        found.extend(seen.into_iter().filter(|(_, n)| *n > 1).map(|(p, _)| (name.clone(), p)));
        at = end;
    }
    found
}

#[test]
fn no_system_call_reads_one_user_pointer_twice() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/syscall");
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(files.len() > 200, "the syscall tree is read: {}", files.len());
    let mut twice = Vec::new();
    for f in &files {
        let src = std::fs::read_to_string(f).expect("a source file");
        for (func, ptr) in double_reads(&src) {
            twice.push(format!("{}: {func} reads {ptr} twice", f.display()));
        }
    }
    assert!(twice.is_empty(), "{twice:#?}");
}

#[test]
fn a_read_twice_is_found_and_one_read_is_not() {
    let once = "fn ok(p: u64) { let mut b = [0u8; 8]; copy_from_user(p, &mut b)?; check(&b); }";
    assert!(double_reads(once).is_empty());
    let twice = "fn bad(p: u64) {\n    let n = read_user_value::<u32>(p)?;\n    check(n);\n                     let mut b = vec![0u8; n as usize];\n    copy_from_user(p, &mut b)?;\n}";
    assert_eq!(double_reads(twice), vec![("bad".to_string(), "p".to_string())]);
    let helper = "fn h(rec: u64) { let a = read::<16>(rec)?; let b = read::<16>( rec )?; }";
    assert_eq!(double_reads(helper), vec![("h".to_string(), "rec".to_string())]);
    // Two pointers, each read once; a comment that names a read is no read.
    let two = "fn two(a: u64, b: u64) { copy_from_user(a, &mut x)?; copy_from_user(b, &mut y)?; \n// copy_from_user(a, &mut z)\n }";
    assert!(double_reads(two).is_empty());
}
