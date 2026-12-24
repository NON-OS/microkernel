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

//! The name as a person reads it: every string literal in the desktop's
//! programs that says the system's name says "NØNOS", in UTF-8, as written.
//! Not "NONOS", "NoNOS", "N0NOS" or "Nonos"; not Ø as an escape (`\u{d8}`,
//! `\xC3\x98`, the Latin-1 `\xD8`), which a byte string shows as "N" alone or
//! a reader cannot check by eye; not "N…", a name cut to its first letter.
//! A name joined to a code identifier (`NONOS_KERNEL_NAME`, `NONOS:KEYID`)
//! is not read by a person and stands; so does a serial line, one that opens
//! with a `[TAG]`, which the test rows match as plain ASCII. Comments are not
//! read. A program's own sources only: not its build script or its tests.

use std::fs;
use std::path::{Path, PathBuf};

/// The sources of the desktop's programs, from this crate.
const PROGRAMS: [&str; 14] = [
    "../capsule_wm/src",
    "../compositor/src",
    "../capsule_desktop_shell/src",
    "../toolkit/src",
    "../city_agora/src",
    "../city_feed/src",
    "../city_neon/src",
    "../city_scene/src",
    "../city_sense/src",
    "../capsule_file_manager/src",
    "../capsule_settings/src",
    "../capsule_login/src",
    "../capsule_process_manager/src",
    "../capsule_city/src",
];

/// A wrong spelling left for the owner of its file to put right, by path
/// under userland/ and the form it has. The test fails once it is right, so
/// the entry goes with it.
const LEFT: [(&str, &str); 1] = [("capsule_settings/src/settings/state/power.rs", "N\\u{d8}NOS")];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if !matches!(name, "tests" | "fuzz" | "target" | "benches" | "examples") {
                sources(&p, out);
            }
        } else if name.ends_with(".rs") && name != "build.rs" {
            out.push(p);
        }
    }
}

/// The body of every string literal in `src`, as written, escapes and all,
/// with the line it starts on. Comments, char literals and lifetimes are
/// stepped over.
fn literals(src: &str) -> Vec<(usize, String)> {
    let c: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut out) = (0, 1, Vec::new());
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    while i < c.len() {
        match (c[i], at(i + 1)) {
            ('\n', _) => {
                line += 1;
                i += 1;
            }
            ('/', '/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            ('/', '*') => {
                let mut depth = 0;
                loop {
                    match (at(i), at(i + 1)) {
                        ('\0', _) => break,
                        ('/', '*') => (depth, i) = (depth + 1, i + 2),
                        ('*', '/') => {
                            (depth, i) = (depth - 1, i + 2);
                            if depth == 0 {
                                break;
                            }
                        }
                        ('\n', _) => (line, i) = (line + 1, i + 1),
                        _ => i += 1,
                    }
                }
            }
            ('\'', _) => {
                if at(i + 1) == '\\' {
                    i += 2;
                    while i < c.len() && c[i] != '\'' {
                        i += 1;
                    }
                    i += 1;
                } else if at(i + 2) == '\'' {
                    i += 3;
                } else {
                    i += 1;
                }
            }
            ('r', '"') | ('r', '#') if i == 0 || !ident(at(i - 1)) || at(i - 1) == 'b' => {
                let mut j = i + 1;
                while at(j) == '#' {
                    j += 1;
                }
                if at(j) != '"' {
                    i += 1;
                    continue;
                }
                let close: String =
                    core::iter::once('"').chain(c[i + 1..j].iter().copied()).collect();
                let body_at = j + 1;
                let rest: String = c[body_at..].iter().collect();
                let end = rest.find(&close).map_or(rest.len(), |e| e);
                let body: String = rest[..end].to_string();
                out.push((line, body.clone()));
                line += body.matches('\n').count();
                i = body_at + body.chars().count() + close.chars().count();
            }
            ('"', _) => {
                let (start, mut j, mut body) = (line, i + 1, String::new());
                while j < c.len() && c[j] != '"' {
                    if c[j] == '\\' {
                        body.push(c[j]);
                        j += 1;
                    }
                    if at(j) == '\n' {
                        line += 1;
                    }
                    body.push(at(j));
                    j += 1;
                }
                out.push((start, body));
                i = j + 1;
            }
            _ => i += 1,
        }
    }
    out
}

fn ident(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

/// Joined to an identifier: what a program reads, not a person.
fn joined(ch: char) -> bool {
    ident(ch) || matches!(ch, ':' | '/' | '.' | '-' | '$' | '{')
}

/// Each way `body` spells the name other than "NØNOS".
fn misspelt(body: &str) -> Vec<String> {
    let serial = body.starts_with('[')
        && body[1..].find(']').is_some_and(|e| {
            e > 0
                && body[1..1 + e]
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || "_-0123456789".contains(c))
        });
    let c: Vec<char> = body.chars().collect();
    let mut out = Vec::new();
    for i in 0..c.len() {
        if c[i] != 'N' || (i > 0 && joined(c[i - 1])) {
            continue;
        }
        let rest: String = c[i + 1..].iter().collect();
        let escaped = [
            "\\u{d8}",
            "\\u{D8}",
            "\\u{00d8}",
            "\\u{00D8}",
            "\\xC3\\x98",
            "\\xc3\\x98",
            "\\xD8",
            "\\xd8",
        ]
        .iter()
        .find(|e| rest.starts_with(*e) && rest[e.len()..].starts_with("NOS"));
        if let Some(e) = escaped {
            out.push(format!("N{e}NOS"));
            continue;
        }
        if rest.starts_with('…') || rest.starts_with("\\u{2026}") || rest.starts_with("...") {
            out.push(format!("N{}", &rest[..rest.chars().next().map_or(0, |c| c.len_utf8())]));
            continue;
        }
        let Some(mid) = rest.chars().next() else { continue };
        let after: String = rest.chars().skip(1).collect();
        let wrong = match mid {
            'Ø' => false,
            'O' | 'o' | '0' | 'ø' | 'Φ' | '∅' | 'Ö' => after.starts_with("NOS"),
            _ => false,
        } || (mid == 'o' && after.starts_with("nos"));
        let next = c.get(i + 5).copied().unwrap_or(' ');
        if wrong && !joined(next) && !serial {
            out.push(c[i..i + 5].iter().collect());
        }
    }
    out
}

#[test]
fn the_rules_catch_each_wrong_form_and_pass_the_right_one() {
    for (body, want) in [
        ("NØNOS does not sleep", 0),
        ("the firmware offers only modes NONOS cannot draw", 1),
        ("NoNOS", 1),
        ("N0NOS Files", 1),
        ("Welcome to Nonos", 1),
        ("N\\u{d8}NOS never sleeps", 1),
        ("N\\xC3\\x98NOS stayed on", 1),
        ("Install N\\xD8NOS", 1),
        ("[SHELL] N\\xC3\\x98NOS", 1),
        ("N…", 1),
        ("NONOS_KERNEL_NAME", 0),
        ("NONOS:KEYID:ED25519:v1", 0),
        ("nonos_libc", 0),
        ("/nonos/disk", 0),
        ("[SHELL] sleep key: NONOS does not sleep; said on screen\\n", 0),
        ("No NOTES", 0),
        ("NOS", 0),
    ] {
        assert_eq!(misspelt(body).len(), want, "{body:?}: {:?}", misspelt(body));
    }
    let src = "// NONOS in a comment\nlet a = 'x'; fn f<'a>() {}\n/* NONOS */ let s = \"NONOS here\";\nlet r = r#\"Nonos\"#;";
    let found: Vec<_> = literals(src)
        .into_iter()
        .flat_map(|(l, b)| misspelt(&b).into_iter().map(move |m| (l, m)))
        .collect();
    assert_eq!(found, [(3, "NONOS".to_string()), (4, "Nonos".to_string())]);
}

#[test]
fn every_string_the_desktop_shows_says_its_name_as_nonos_in_utf8() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = here.join("..");
    let (mut bad, mut left, mut files) = (Vec::new(), Vec::new(), 0);
    for program in PROGRAMS {
        let mut paths = Vec::new();
        sources(&here.join(program), &mut paths);
        assert!(!paths.is_empty(), "{program}: no sources read");
        for p in paths {
            files += 1;
            let src = fs::read_to_string(&p).unwrap_or_default();
            let rel = p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            for (line, body) in literals(&src) {
                for m in misspelt(&body) {
                    match LEFT.iter().any(|(f, form)| *f == rel && *form == m) {
                        true => left.push((rel.clone(), m)),
                        false => bad.push(format!("{rel}:{line}: {m:?} in {body:?}")),
                    }
                }
            }
        }
    }
    assert!(files > 500, "{files} files read");
    assert!(bad.is_empty(), "the name spelt another way than NØNOS:\n{}", bad.join("\n"));
    for (f, form) in LEFT {
        assert!(
            left.iter().any(|(g, m)| g == f && m == form),
            "{f} no longer says {form}: take it off LEFT"
        );
    }
}
