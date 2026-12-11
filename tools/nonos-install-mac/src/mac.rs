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
}

/// The real Mac, logging to `log` and to the terminal.
pub struct System {
    pub log: std::fs::File,
}

impl System {
    fn stamp() -> String {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        format!("{}", now.map(|d| d.as_secs()).unwrap_or(0))
    }
}

impl Mac for System {
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran {
        self.log(&format!("run: {prog} {}", args.join(" ")));
        let out = Command::new(prog).args(args).stdin(Stdio::null()).output();
        let ran = match out {
            Ok(o) => Ran { ok: o.status.success(), out: o.stdout },
            Err(e) => {
                self.log(&format!("  could not start {prog}: {e}"));
                Ran { ok: false, out: Vec::new() }
            }
        };
        self.log(&format!(
            "  {} ({} bytes out)",
            if ran.ok { "ok" } else { "failed" },
            ran.out.len()
        ));
        ran
    }

    fn interactive(&mut self, prog: &str, args: &[&str]) -> bool {
        self.log(&format!("run (asks the person): {prog} {}", args.join(" ")));
        let ok = Command::new(prog).args(args).status().is_ok_and(|s| s.success());
        self.log(&format!("  {}", if ok { "ok" } else { "failed" }));
        ok
    }

    fn log(&mut self, line: &str) {
        println!("{line}");
        let _ = writeln!(self.log, "{} {line}", Self::stamp());
    }

    fn write(&mut self, path: &str, bytes: &[u8], exec: bool) -> bool {
        use std::os::unix::fs::PermissionsExt;
        let ok = std::fs::write(path, bytes).is_ok()
            && std::fs::set_permissions(
                path,
                std::fs::Permissions::from_mode(if exec { 0o755 } else { 0o644 }),
            )
            .is_ok();
        self.log(&format!(
            "write {path} ({} bytes): {}",
            bytes.len(),
            if ok { "ok" } else { "failed" }
        ));
        ok
    }

    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(path).ok()
    }
}
