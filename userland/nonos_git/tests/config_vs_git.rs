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
//! Git's config syntax against `git config` itself: random files read by
//! both and compared entry for entry (or both refused), values written here
//! and read back by git, and identities cleaned as `git var` cleans them.

mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::{git_available, DirStorage, Scratch};
use nonos_git::{
    clean_ident, config_entries, config_get, config_set, identity, ConfigSetError, IdentityError,
    Storage,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[(self.next() % of.len() as u64) as usize]
    }
}

/// `git config -f <file> <args>`: its stdout and exit code.
fn gitc(file: &Path, args: &[&str]) -> (String, i32) {
    let out = Command::new("git")
        .args(["config", "-f"])
        .arg(file)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git config");
    (String::from_utf8(out.stdout).unwrap(), out.status.code().unwrap_or(-1))
}

const HEADERS: [&str; 9] = [
    "[user]",
    "[User]",
    "[USER]",
    "  [user]  ",
    "[user] # c",
    "[core]",
    "[remote \"Origin\"]",
    "[remote \"a\\\"b\"]",
    "[branch.Main]",
];
const KEYS: [&str; 6] = ["name", "Name", "email", "EMAIL", "bare", "x-y"];
const VALUES: [&str; 25] = [
    "Ada\tLovelace",
    "  Ada  ",
    "\"  quoted spaces  \"",
    "a # comment",
    "a ; comment",
    "\"a # not\"",
    "say \\\"hi\\\"",
    "tab\\there",
    "line\\nbreak",
    "back\\\\slash",
    "\"half\" open",
    "x\\b",
    "",
    "ünïcødé",
    "a\\\n  continued",
    "<ada@example.com>",
    "\"unterminated",
    "bad\\q escape",
    "trailing\\",
    "\t lead tab",
    "mid\"dle\"quote",
    "a=b=c",
    "cr\rinside",
    "\"cr\rquoted\"",
    "crend\r",
];

fn random_config(rng: &mut Rng) -> String {
    let mut out = String::new();
    for _ in 0..(rng.next() % 4 + 1) {
        out.push_str(rng.pick(&HEADERS));
        out.push('\n');
        for _ in 0..(rng.next() % 4) {
            let key = rng.pick(&KEYS);
            match rng.next() % 8 {
                0 => out.push_str(&format!("\t{key}\n")),
                1 => out.push_str("# a comment line\n"),
                _ => out.push_str(&format!("\t{key} = {}\n", rng.pick(&VALUES))),
            }
        }
    }
    out
}

#[test]
fn random_files_read_as_git_reads_them() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("config_read");
    let file = scratch.path.join("c");
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut refused, mut read) = (0, 0);
    for case in 0..1500 {
        let text = random_config(&mut rng);
        fs::write(&file, &text).unwrap();
        let (theirs, code) = gitc(&file, &["--list", "-z"]);
        let ours = config_entries(&text);
        if code != 0 {
            assert!(ours.is_err(), "case {case}: git refused, this read it:\n{text}");
            refused += 1;
            continue;
        }
        let ours = ours.unwrap_or_else(|e| panic!("case {case}: refused {e:?}, git read:\n{text}"));
        let theirs: Vec<String> =
            theirs.split('\0').filter(|s| !s.is_empty()).map(String::from).collect();
        let ours: Vec<String> = ours
            .iter()
            .map(|e| {
                let name = match &e.subsection {
                    Some(sub) => format!("{}.{sub}.{}", e.section, e.key),
                    None => format!("{}.{}", e.section, e.key),
                };
                // `--list -z` prints a key with no `=` without a value.
                match &e.value {
                    None => name,
                    Some(v) => format!("{name}\n{v}"),
                }
            })
            .collect();
        assert_eq!(ours, theirs, "case {case}:\n{text}");
        for key in ["name", "email"] {
            let (want, code) = gitc(&file, &["--get", &format!("user.{key}")]);
            let got = config_get(&text, "user", key).unwrap().map(|e| e.value.unwrap_or_default());
            match code {
                0 => assert_eq!(got.as_deref(), Some(want.strip_suffix('\n').unwrap())),
                1 => assert_eq!(got, None, "case {case}"),
                c => panic!("case {case}: git --get exited {c}"),
            }
        }
        read += 1;
    }
    // Both kinds of file are met often enough to mean something.
    assert!(refused > 100 && read > 100, "refused {refused}, read {read}");
}

#[test]
fn values_written_here_read_back_from_git_unchanged() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("config_write");
    let file = scratch.path.join("c");
    let tricky = [
        "Ada Lovelace",
        " lead",
        "trail ",
        "\tboth\t",
        "has # hash",
        "has ; semi",
        "q\"uote",
        "back\\slash",
        "new\nline",
        "tab\there",
        "bs\u{8}",
        "",
        "ünïcødé ✓",
        "a=b",
        "\"",
        "\\",
        "cr\rmid",
        "crend\r",
        "\rcrstart",
    ];
    let starts = [
        "",
        "[user]\n\tname = old\n",
        "[core]\n\tbare = false\n",
        "[user] name = inline\n",
        "[user]\n\tname = a\\\n b\n\temail = e\n",
        // Found by fuzzing: a last value running onto the next line took a
        // section added after it into itself.
        "[core]\n\tx = a\\\n",
        // And an entry on its header's line that runs on.
        "[user] x = a\\\n b\n",
    ];
    for start in starts {
        for value in tricky {
            let once = config_set(start, "user", "name", value).unwrap();
            fs::write(&file, &once).unwrap();
            let (got, code) = gitc(&file, &["--get", "user.name"]);
            assert_eq!(code, 0, "git refused what was written:\n{once}");
            assert_eq!(got.strip_suffix('\n').unwrap(), value, "start {start:?}:\n{once}");
            assert_eq!(
                config_get(&once, "user", "name").unwrap().and_then(|e| e.value).as_deref(),
                Some(value)
            );
            // Setting again changes nothing, and leaves one value.
            assert_eq!(config_set(&once, "user", "name", value).unwrap(), once);
            let (all, _) = gitc(&file, &["--get-all", "user.name"]);
            assert_eq!(all.matches('\n').count(), 1 + value.matches('\n').count(), "{once}");
            // Other entries are kept as they were.
            if start.contains("email = e") {
                assert_eq!(gitc(&file, &["--get", "user.email"]).0, "e\n");
            }
        }
    }
}

#[test]
fn identities_are_cleaned_as_git_cleans_them() {
    if !git_available() {
        return;
    }
    let names = [
        "Ada Lovelace",
        "  Ada  ",
        "<Ada>",
        "Ada <x>",
        "...Ada,",
        "\"Ada\"",
        "Ad\na",
        "'Ada'",
        "A.",
        "x\\",
    ];
    for name in names {
        let out = Command::new("git")
            .args([
                "-c",
                &format!("user.name={name}"),
                "-c",
                "user.email=e@x",
                "var",
                "GIT_AUTHOR_IDENT",
            ])
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("HOME", "/nonexistent")
            .output()
            .unwrap();
        let ident = String::from_utf8(out.stdout).unwrap();
        let theirs = &ident[..ident.find(" <").unwrap()];
        assert_eq!(clean_ident(name), theirs, "{name:?}");
    }
    // A name that cleans to nothing: git refuses it, and so does this.
    let out = Command::new("git")
        .args(["-c", "user.name=<,>", "-c", "user.email=e@x", "var", "GIT_AUTHOR_IDENT"])
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(clean_ident("<,>"), "");
}

#[test]
fn the_repository_config_wins_over_the_global_one_and_gaps_are_named() {
    let scratch = Scratch::new("identity");
    let mut s = DirStorage::new(scratch.path.clone());
    s.create_dir_all(".git").unwrap();
    s.create_dir_all("home").unwrap();
    let home = DirStorage::new(scratch.path.clone());
    let global = Some((&home, "home/.gitconfig"));
    assert_eq!(identity(&s, ".git", global), Err(IdentityError::Unset { name: true, email: true }));
    s.write("home/.gitconfig", b"[user]\n\tname = Global Name\n").unwrap();
    assert_eq!(
        identity(&s, ".git", global),
        Err(IdentityError::Unset { name: false, email: true })
    );
    s.write("home/.gitconfig", b"[user]\n\tname = Global Name\n\temail = g@x\n").unwrap();
    let id = identity(&s, ".git", global).unwrap();
    assert_eq!((id.name.as_str(), id.email.as_str()), ("Global Name", "g@x"));
    s.write(".git/config", b"[user]\n\temail = repo@x\n").unwrap();
    let id = identity(&s, ".git", global).unwrap();
    assert_eq!((id.name.as_str(), id.email.as_str()), ("Global Name", "repo@x"));
    // Without a global file, the repository's alone.
    assert_eq!(
        identity::<_, DirStorage>(&s, ".git", None),
        Err(IdentityError::Unset { name: true, email: false })
    );
    // A broken file is named with its line, not skipped.
    s.write(".git/config", b"[user]\n\temail = \"open\n").unwrap();
    assert_eq!(
        identity(&s, ".git", global),
        Err(IdentityError::Config { path: ".git/config".into(), line: 2 })
    );
    s.write(".git/config", b"[user]\n\tname = <>\n\temail = r@x\n").unwrap();
    assert_eq!(identity(&s, ".git", global), Err(IdentityError::EmptyName));
    // A key with no value is a bad variable at its line, as git says.
    s.write(".git/config", b"[user]\n\temail = r@x\n\tname\n").unwrap();
    assert_eq!(
        identity(&s, ".git", global),
        Err(IdentityError::Config { path: ".git/config".into(), line: 3 })
    );
}

#[test]
fn a_key_with_several_values_is_not_overwritten_here_or_by_git() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("config_multi");
    let file = scratch.path.join("c");
    let text = "[User]\n\tNAME = x\n[user]\n\tname = y\n";
    assert_eq!(config_set(text, "user", "name", "z"), Err(ConfigSetError::MultipleValues));
    fs::write(&file, text).unwrap();
    let (_, code) = gitc(&file, &["user.name", "z"]);
    assert_eq!(code, 5, "git refuses too");
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}
