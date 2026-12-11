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

//! One boot of vfs as the shell meets it: the file table filled from the
//! disk as the boot load stages it (every file owned by pid 0, the kernel
//! client), and a persist that goes through the owner check of the store and the
//! block layer. A step can be made to fail, or the machine to stop at it.

use super::found::{find, Found};
use super::keep::{keep, Fail};
use super::place::PATH;
use super::seen::{Guard, Seen};
use crate::store::{OpenMode, Store};
use crate::vfs_disk::run::load;

/// The pid of the shell in these proofs.
pub const SHELL: u32 = 80;
/// The most a hand-over carries (`nonos_lock::roots_wire::ROOTS_MAX`).
pub const MAX: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Dirs,
    Unlink,
    Write,
    Persist,
}

pub struct Model {
    pub ram: Store,
    /// The store status as vfs answers it: code, settled, early records in.
    pub status: (u32, bool, bool),
    pub keeping: bool,
    /// The step that answers false, once.
    pub fail: Option<At>,
    /// The step the machine stops at: it and every later one do nothing.
    pub stop: Option<At>,
    stopped: bool,
}

pub fn path() -> &'static str {
    core::str::from_utf8(PATH).expect("the path is text")
}

/// A boot: what the load stages from the disk as it stands.
pub fn boot() -> Model {
    let mut shell = unbound();
    shell.bind();
    shell
}

/// A boot where no disk service answers yet: nothing staged, code 1, and
/// the store settled after its wait while it keeps looking.
pub fn unbound() -> Model {
    let (ram, status) = (Store::new(), (1, true, true));
    Model { ram, status, keeping: true, fail: None, stop: None, stopped: false }
}

/// The check as it stands after the hand-over of what the boot found.
pub fn handed(shell: &mut Model) -> Guard {
    match find(shell, MAX) {
        Found::File(bytes) => Guard::new(Seen::List(bytes)),
        _ => Guard::new(Seen::Nothing),
    }
}

/// One boot that hands over what it finds and then writes `bytes`.
pub fn write(shell: &mut Model, bytes: &[u8]) -> Result<(), Fail> {
    let mut guard = handed(shell);
    keep(shell, &mut guard, bytes, MAX)
}

impl Model {
    /// The disk binds and the load stages it whole, as the store adopts
    /// it: a name the file table already holds keeps the copy it has
    /// (capsule_vfs store/fdtable/packages.rs).
    pub fn bind(&mut self) {
        for (name, data) in load().expect("the store loads") {
            if self.ram.stat(&name).is_ok() {
                continue;
            }
            let parent = &name[..name.rfind('/').unwrap_or(0)];
            if !parent.is_empty() {
                self.ram.mkdir_all(parent, 0).expect("the parent");
            }
            let fd = self.ram.open(&name, 0, OpenMode::REPLACE).expect("staged");
            self.ram.write(fd, 0, &data).expect("staged bytes");
            self.ram.close(fd, 0).expect("closed");
        }
        self.status = (0, true, true);
    }

    /// Whether step `at` runs; false once the machine stopped.
    pub(super) fn runs(&mut self, at: At) -> bool {
        self.stopped |= self.stop == Some(at);
        !self.stopped
    }

    pub(super) fn fails(&mut self, at: At) -> bool {
        self.fail.take_if(|f| *f == at).is_some()
    }
}
