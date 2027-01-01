// NONOS Operating System (AGPL-3.0-or-later)
//! The real Mac of mac.rs, run on this host with its ordinary commands: a
//! step goes on to its end and stays in the log whatever becomes of the
//! terminal it is shown on.

use crate::mac::{Mac, System};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn logging_to(path: &Path) -> System {
    let log = std::fs::File::create(path).unwrap();
    System { log, home: "/nowhere".into(), owner: None }
}

fn scratch(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("nonos-mac-{tag}-{}.log", std::process::id()))
}

/// This test starts itself again with a pipe for a terminal, closes the
/// pipe, and then lets that run log: as `partition | head` would between
/// the shrink and the record.
#[test]
fn a_terminal_that_is_gone_stops_no_step() {
    const LOG: &str = "NONOS_TEST_LOG";
    if let Some(path) = std::env::var_os(LOG) {
        println!("ready");
        std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
        let mut mac = logging_to(Path::new(&path));
        mac.log("one step");
        mac.log("and the next");
        return;
    }
    let path = scratch("gone");
    let me = "tests::mac_tests::a_terminal_that_is_gone_stops_no_step";
    let mut run = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", me, "--nocapture"])
        .env(LOG, &path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let shown = BufReader::new(run.stdout.take().unwrap());
    // `lines` holds the pipe; it closes when the search ends.
    assert!(shown.lines().any(|l| l.unwrap().contains("ready")));
    drop(run.stdin.take());
    run.wait().unwrap();
    let log = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert!(log.contains("one step") && log.contains("and the next"), "{log:?}");
}

/// What a command that fails says of it is in the log, a program that is
/// not there among them; one that succeeds adds nothing but its outcome.
#[test]
fn a_command_that_fails_leaves_its_own_words_in_the_log() {
    let path = scratch("words");
    let mut mac = logging_to(&path);
    let ran = mac.run("sh", &["-c", "echo shown; echo Error: -69 >&2; echo in use >&2; exit 1"]);
    assert!(!ran.ok && ran.out == b"shown\n");
    assert!(!mac.run("nonos-no-such-program", &[]).ok);
    assert!(mac.run("sh", &["-c", "echo a warning >&2"]).ok);
    let many = "i=0; while [ $i -lt 99 ]; do echo line $i >&2; i=$((i+1)); done; exit 1";
    assert!(!mac.run("sh", &["-c", many]).ok);
    let log = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    // Past the time each line starts with.
    let said: Vec<&str> = log.lines().filter_map(|l| l.split_once(' ')).map(|l| l.1).collect();
    assert_eq!(said[1..4], ["  failed (6 bytes out)", "  Error: -69", "  in use"]);
    assert!(said[6].starts_with("  could not start nonos-no-such-program: "), "{said:?}");
    assert!(said[8] == "  ok (0 bytes out)" && !said.contains(&"  a warning"), "{said:?}");
    let lines = said.iter().filter(|l| l.starts_with("  line ")).count();
    assert_eq!(lines, 20, "a flood is cut short");
}
