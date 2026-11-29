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

//! The help pages: one for exactly each name the session runs, written to
//! fit the terminal, and every example on them a line the shell runs.

use crate::kit::{Lines, Script};
use nonos_shell::host::{Attest, Mem, Proc};
use nonos_shell::session::pages::{find, PAGES};
use nonos_shell::session::{Session, CONTROL, FILTERS, NAMES};
use std::collections::HashMap;

fn run(line: &str) -> (i32, Vec<String>) {
    let mut s = Session::default();
    let mut out = Lines::default();
    let mut services = HashMap::new();
    for n in ["nsh.front", "net.sockets", "net.dns"] {
        services.insert(n.as_bytes().to_vec(), (4488, 9));
    }
    let mut host = Script {
        random: Some(7),
        wall_ms: Some(1_795_000_000_000),
        uptime_ms: Some(61_000),
        mem: Some(Mem { total: 4 << 30, used: 1 << 30 }),
        procs: Some(vec![Proc { pid: 1, ppid: 0, state: 1, name: b"init".to_vec() }]),
        attest: Some(Attest {
            kernel_sig_ok: true,
            secure_boot: true,
            attested: true,
            proof: 0,
            kernel_blake3: [1; 32],
            program_hash: [2; 32],
        }),
        services: Some(services),
        ..Script::default()
    };
    s.run_line(line.as_bytes(), &mut out, &mut host);
    (s.last_status, out.text())
}

#[test]
fn every_name_has_a_page_and_every_page_a_name() {
    let names: Vec<&[u8]> = NAMES.iter().chain(FILTERS).chain(CONTROL).copied().collect();
    for n in &names {
        assert!(find(n).is_some(), "no page for {}", String::from_utf8_lossy(n));
    }
    for p in PAGES {
        assert!(
            names.contains(&p.name),
            "a page for {}, which the shell does not run",
            String::from_utf8_lossy(p.name)
        );
    }
    assert_eq!(PAGES.len(), names.len(), "one page each");
}

#[test]
fn every_page_fits_the_terminal() {
    for p in PAGES {
        let name = String::from_utf8_lossy(p.name);
        assert!(
            !p.summary.is_empty() && !p.summary.ends_with(b"."),
            "{name}: a summary is a phrase"
        );
        assert!(!p.usage.is_empty() && !p.body.is_empty(), "{name}");
        for l in p.usage.iter().chain(p.body) {
            assert!(l.len() + 2 <= 78, "{name}: {}", String::from_utf8_lossy(l));
        }
        for l in p.examples {
            assert!(l.len() + 4 <= 78, "{name}: {}", String::from_utf8_lossy(l));
        }
        if let Some(also) = p.also {
            assert!(find(also).is_some(), "{name}: see also {}", String::from_utf8_lossy(also));
        }
    }
}

/// An example with a place for the reader to fill, which is not run.
fn template(e: &str) -> bool {
    e.contains("...")
        || e.split(' ').any(|w| w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase()))
}

#[test]
fn every_example_is_a_line_the_shell_runs() {
    // Each needs what a session's host may refuse (files, the network, a
    // capability the login holds), so it may fail, but never as a line the
    // shell cannot read or a name it does not know.
    let mut ran = 0;
    for p in PAGES {
        for e in p.examples {
            let e = std::str::from_utf8(e).expect("ASCII");
            if template(e) {
                continue;
            }
            let (_, out) = run(e);
            for l in &out {
                assert!(
                    !l.contains("command not found")
                        && !l.starts_with("syntax")
                        && !l.starts_with("usage:"),
                    "{e}: {l}"
                );
            }
            ran += 1;
        }
    }
    assert!(ran > 60, "{ran}");
}

#[test]
fn help_lists_each_command_with_what_it_does() {
    let (status, out) = run("help");
    assert_eq!(status, 0);
    assert!(out.contains(&"  seq       print a column of numbers".to_string()), "{out:?}");
    assert!(out.contains(&"Filters, after |".to_string()));
    assert!(out.iter().any(|l| l.starts_with("  if ")));
    assert!(
        !out.iter().any(|l| l.starts_with("  fi ")),
        "a word that is part of another is not listed alone"
    );
    for l in &out {
        assert!(l.len() <= 80, "{l}");
    }
    assert_eq!(run("commands").1, out);
}

#[test]
fn help_and_man_print_a_page() {
    let (status, out) = run("man seq");
    assert_eq!(status, 0);
    assert_eq!(out[0], "seq - print a column of numbers");
    assert!(out.contains(&"  seq FIRST STEP LAST".to_string()));
    assert!(out.contains(&"  Try:".to_string()));
    assert_eq!(run("help seq").1, out);
    let (_, svc) = run("help svc");
    assert_eq!(svc.last().map(String::as_str), Some("  See also: service"));
}

#[test]
fn a_name_with_no_page_says_so_and_fails() {
    let (status, out) = run("man nosuch");
    assert_eq!(status, 1);
    assert_eq!(out, ["man: no command named nosuch; help lists them"]);
    let (status, out) = run("man");
    assert_eq!((status, out), (1, vec!["usage: man NAME".to_string()]));
    let (_, out) = run("help a b");
    assert_eq!(out, ["usage: help [NAME]"]);
}

#[test]
fn the_menu_describes_each_command_from_its_page() {
    use nonos_shell::edit::{Catalog, SessionCatalog};
    let s = Session::default();
    let mut all = Vec::new();
    SessionCatalog(&s).commands(&mut all);
    let seq = all.iter().find(|e| e.name == b"seq").expect("seq");
    assert_eq!(seq.about, b"print a column of numbers");
    assert!(all.iter().all(|e| !e.about.is_empty()));
    let mut args = Vec::new();
    SessionCatalog(&s).arguments(b"man", &mut args);
    assert!(args.iter().any(|e| e.name == b"grep"), "man completes filters too");
}

/// A line that uses each flag the table offers, by command and flag.
const FLAG_USES: &[(&str, &str, &str)] = &[
    ("grep", "-i", "seq 3 | grep -i 1"),
    ("grep", "-v", "seq 3 | grep -v 1"),
    ("grep", "-n", "seq 3 | grep -n 1"),
    ("grep", "-c", "seq 3 | grep -c 1"),
    ("sort", "-n", "seq 3 | sort -n"),
    ("sort", "-r", "seq 3 | sort -r"),
    ("sort", "-u", "seq 3 | sort -u"),
    ("uniq", "-c", "seq 3 | uniq -c"),
    ("cut", "-d", "echo a:b | cut -d : -f 2"),
    ("cut", "-f", "echo a b | cut -f 2"),
    ("wc", "-l", "seq 3 | wc -l"),
    ("wc", "-w", "seq 3 | wc -w"),
    ("wc", "-c", "seq 3 | wc -c"),
    ("head", "-n", "seq 3 | head -n 1"),
    ("tail", "-n", "seq 3 | tail -n 1"),
    ("hash", "-a", "hash -a sha512 x"),
    ("hex", "-d", "hex -d 61"),
    ("b64", "-d", "b64 -d YQ=="),
    ("test", "-eq", "test 1 -eq 1"),
    ("test", "-ne", "test 1 -ne 2"),
    ("test", "-lt", "test 1 -lt 2"),
    ("test", "-le", "test 1 -le 1"),
    ("test", "-gt", "test 2 -gt 1"),
    ("test", "-ge", "test 2 -ge 2"),
    ("test", "-n", "test -n x"),
    ("test", "-z", "test -z ''"),
];

#[test]
fn every_flag_offered_is_one_the_command_takes() {
    use nonos_shell::session::pages::FLAGS;
    let mut offered = 0;
    for (name, flags) in FLAGS {
        let name = std::str::from_utf8(name).expect("ASCII");
        assert!(find(name.as_bytes()).is_some(), "{name} has flags but no page");
        for (flag, about) in *flags {
            let flag = std::str::from_utf8(flag).expect("ASCII");
            assert!(!about.is_empty(), "{name} {flag}");
            let line = FLAG_USES
                .iter()
                .find(|(n, f, _)| *n == name && *f == flag)
                .unwrap_or_else(|| panic!("no proof uses {name} {flag}"))
                .2;
            let (status, out) = run(line);
            assert_eq!(status, 0, "{line}: {out:?}");
            offered += 1;
        }
    }
    assert_eq!(offered, FLAG_USES.len(), "every use is of a flag offered");
}

#[test]
fn tab_offers_a_commands_flags_with_what_they_do() {
    use nonos_shell::edit::complete::{candidates, context};
    use nonos_shell::edit::SessionCatalog;
    let s = Session::default();
    let cat = SessionCatalog(&s);
    let line = b"seq 3 | grep -";
    let got = candidates(&context(line, line.len()), &cat);
    let names: Vec<&[u8]> = got.iter().map(|e| &e.name[..]).collect();
    assert_eq!(names, [b"-c" as &[u8], b"-i", b"-n", b"-v"]);
    assert_eq!(got[1].about, b"ignore case");
    let line = b"hash -";
    let got = candidates(&context(line, line.len()), &cat);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].name, b"-a");
}
