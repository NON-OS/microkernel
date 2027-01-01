// NONOS Operating System (AGPL-3.0-or-later)
//! The commands the installer runs, and its log. Every command goes through
//! `Mac::run`, which logs it and its outcome before anything reads the
//! result; on a Mac that is the real program, in the tests recorded output.

use std::io::Write;
use std::process::{Command, Stdio};

pub struct Ran {
    pub ok: bool,
    pub out: Vec<u8>,
}

pub trait Mac {
    /// Run `prog` with `args`, its output captured.
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran;
    /// Run `prog` on the terminal, for the steps that ask the person for a
    /// password (diskutil apfs unlockVolume).
    fn interactive(&mut self, prog: &str, args: &[&str]) -> bool;
    fn log(&mut self, line: &str);
    /// Write `bytes` to `path`, executable when `exec`.
    fn write(&mut self, path: &str, bytes: &[u8], exec: bool) -> bool;
    /// The bytes at `path`, if it can be read.
    fn read(&mut self, path: &str) -> Option<Vec<u8>>;
    /// As `read`, only a file of at most `most` bytes.
    fn read_at_most(&mut self, path: &str, most: usize) -> Option<Vec<u8>> {
        self.read(path).filter(|b| b.len() <= most)
    }
    /// Make the folder `path` and those above it, never through a link.
    fn make_dir(&mut self, path: &str) -> bool;
    /// As `write`, only onto the volume `device` (files.rs `write_on`).
    fn write_on(&mut self, device: &str, path: &str, bytes: &[u8], exec: bool) -> bool;
    /// Write `bytes` to `path` for the user of this process alone: the file 0600
    /// in a folder made, where missing, 0700 (files.rs `write_private`).
    fn write_private(&mut self, path: &str, bytes: &[u8]) -> bool;
}

/// The real Mac, logging to `log` and to the terminal.
pub struct System {
    pub log: std::fs::File,
    /// The invoking person home and, under sudo, who they are: what the
    /// installer makes there is theirs (files.rs `Owner`).
    pub home: String,
    pub owner: crate::files::Owner,
}

impl System {
    fn owner_of(&self, path: &str) -> crate::files::Owner {
        self.owner.filter(|_| path.starts_with(&format!("{}/", self.home)))
    }

    fn stamp() -> String {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        format!("{}", now.map(|d| d.as_secs()).unwrap_or(0))
    }
}

impl Mac for System {
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran {
        self.log(&format!("run: {prog} {}", args.join(" ")));
        let out = Command::new(prog).args(args).stdin(Stdio::null()).output();
        let (ok, out, said) = match out {
            Ok(o) => (o.status.success(), o.stdout, o.stderr),
            Err(e) => (false, Vec::new(), format!("could not start {prog}: {e}").into_bytes()),
        };
        self.log(&format!("  {} ({} bytes out)", if ok { "ok" } else { "failed" }, out.len()));
        // The reason a command gives is on its stderr alone; 20 lines hold it.
        if !ok {
            let said = String::from_utf8_lossy(&said);
            said.lines().take(20).for_each(|l| self.log(&format!("  {l}")));
        }
        Ran { ok, out }
    }

    fn interactive(&mut self, prog: &str, args: &[&str]) -> bool {
        self.log(&format!("run (asks the person): {prog} {}", args.join(" ")));
        let ok = Command::new(prog).args(args).status().is_ok_and(|s| s.success());
        self.log(&format!("  {}", if ok { "ok" } else { "failed" }));
        ok
    }

    fn log(&mut self, line: &str) {
        // Not println!, which panics once the terminal is gone: a run must not
        // end between a change and its record for want of a reader.
        let _ = writeln!(std::io::stdout(), "{line}");
        let _ = writeln!(self.log, "{} {line}", Self::stamp());
    }

    fn write(&mut self, path: &str, bytes: &[u8], exec: bool) -> bool {
        let ok = crate::files::write(std::path::Path::new(path), bytes, exec, self.owner_of(path));
        let said = if ok { "ok" } else { "failed (a link on the path, or the write)" };
        self.log(&format!("write {path} ({} bytes): {said}", bytes.len()));
        ok
    }

    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        crate::files::read(std::path::Path::new(path))
    }

    fn read_at_most(&mut self, path: &str, most: usize) -> Option<Vec<u8>> {
        crate::files::read_at_most(std::path::Path::new(path), most)
    }

    fn write_on(&mut self, device: &str, path: &str, bytes: &[u8], exec: bool) -> bool {
        let ok = crate::files::write_on(device, std::path::Path::new(path), bytes, exec);
        let said =
            if ok { "ok" } else { "failed (not on that volume, a link on the path, or the write)" };
        self.log(&format!("write {path} on {device} ({} bytes): {said}", bytes.len()));
        ok
    }

    fn write_private(&mut self, path: &str, bytes: &[u8]) -> bool {
        let ok = crate::files::write_private(std::path::Path::new(path), bytes);
        let said = if ok { "ok" } else { "failed (a link on the path, or the write)" };
        self.log(&format!("write {path}, root's alone ({} bytes): {said}", bytes.len()));
        ok
    }

    fn make_dir(&mut self, path: &str) -> bool {
        let ok = crate::files::make_dir(std::path::Path::new(path), self.owner_of(path));
        let said = if ok { "ok" } else { "failed (a link on the path?)" };
        self.log(&format!("make folder {path}: {said}"));
        ok
    }
}
