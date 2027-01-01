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
