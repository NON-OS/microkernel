// NONOS Operating System (AGPL-3.0-or-later)
//! The recorded Mac (fixture.rs) where something else happens at a command:
//! another program changes a disk, or a tool answers what it never should.

use super::fixture::Recorded;
use crate::mac::{Mac, Ran};

/// `at` is asked first, with each command, and answers in place of the Mac.
pub struct Hooked<'a> {
    pub mac: &'a mut Recorded,
    pub at: fn(&mut Recorded, &str) -> Option<Ran>,
}

impl Mac for Hooked<'_> {
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran {
        let said = (self.at)(self.mac, &format!("{prog} {}", args.join(" ")));
        said.unwrap_or_else(|| self.mac.run(prog, args))
    }
    fn interactive(&mut self, prog: &str, args: &[&str]) -> bool {
        let said = (self.at)(self.mac, &format!("{prog} {}", args.join(" ")));
        said.map_or_else(|| self.mac.interactive(prog, args), |r| r.ok)
    }
    fn log(&mut self, line: &str) {
        self.mac.log(line)
    }
    fn write(&mut self, path: &str, bytes: &[u8], exec: bool) -> bool {
        self.mac.write(path, bytes, exec)
    }
    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        self.mac.read(path)
    }
    fn make_dir(&mut self, path: &str) -> bool {
        self.mac.make_dir(path)
    }
    fn write_on(&mut self, device: &str, path: &str, bytes: &[u8], exec: bool) -> bool {
        self.mac.write_on(device, path, bytes, exec)
    }
    fn write_private(&mut self, path: &str, bytes: &[u8]) -> bool {
        self.mac.write_private(path, bytes)
    }
}
