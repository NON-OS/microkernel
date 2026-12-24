// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What sh answers a builtin with: the wall clock, a file, a directory a
//! wildcard is matched against, and its own standard input for `read`.
//! Everything else is refused, as a headless host may: randomness, uptime,
//! memory and the process table.

use nonos_shell::glob::{Listed, MAX_LISTED};
use nonos_shell::host::{Host, Mem, Proc};
use nonos_shell::out::ShellOut;
use std::io::{BufRead, Read, Write};

pub struct Std;

impl Host for Std {
    fn random(&mut self, _: &mut [u8]) -> bool {
        false
    }
    fn wall_ms(&mut self) -> Option<u64> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?;
        u64::try_from(now.as_millis()).ok()
    }
    fn uptime_ms(&mut self) -> Option<u64> {
        None
    }
    fn mem(&mut self) -> Option<Mem> {
        None
    }
    fn procs(&mut self) -> Option<Vec<Proc>> {
        None
    }
    fn read_file(&mut self, path: &[u8], max: usize) -> Option<Vec<u8>> {
        let path = std::str::from_utf8(path).ok()?;
        let mut bytes = Vec::new();
        let f = std::fs::File::open(path).ok()?;
        f.take(max as u64 + 1).read_to_end(&mut bytes).ok()?;
        (bytes.len() <= max).then_some(bytes)
    }
    /// One entry past the bound is read, so the shell says the pattern
    /// passed it rather than match a part of the directory.
    fn list_dir(&mut self, dir: &[u8]) -> Listed {
        let Ok(dir) = std::str::from_utf8(if dir.is_empty() { b"." } else { dir }) else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let entry =
            |e: std::fs::DirEntry| (e.file_name().as_encoded_bytes().to_vec(), e.path().is_dir());
        entries.map_while(Result::ok).take(MAX_LISTED.saturating_add(1)).map(entry).collect()
    }
    fn read_line(&mut self) -> Option<Vec<u8>> {
        let mut line = Vec::new();
        let n = std::io::stdin().lock().read_until(b'\n', &mut line).ok()?;
        if n == 0 {
            return None;
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        }
        Some(line)
    }
}

/// Each line the session writes, on standard output with its newline.
pub struct Out;

impl ShellOut for Out {
    fn writeln(&mut self, line: &[u8]) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(line).and_then(|()| out.write_all(b"\n"));
    }
}
