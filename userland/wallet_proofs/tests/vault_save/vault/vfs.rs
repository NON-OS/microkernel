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

//! The store in memory, answering the calls by the rules of vfs: a file is
//! its maker's, a rewrite does not change that, and only the maker keeps it
//! (capsule_vfs store/fdtable/persist.rs).

use std::cell::RefCell;
use std::collections::HashMap;

use nonos_libc::mk_getpid;

use super::answer::Answer;

pub(super) const HDR_LEN: usize = 20;
pub(super) const OP_OPEN: u16 = 1;
pub(super) const OP_CLOSE: u16 = 2;
pub(super) const OP_WRITE: u16 = 4;
pub(super) const OP_MKDIR: u16 = 8;
pub(super) const OP_UNLINK: u16 = 9;
pub(super) const OP_STORE_PERSIST: u16 = 17;
pub(super) const O_CREATE: u32 = 1 << 0;
pub(super) const O_TRUNC: u32 = 1 << 1;

const EACCES: i32 = -13;
const ENOENT: i32 = -2;
const FD: u32 = 3;
/// The maker of what boot read from the disk.
const NOBODY: u32 = u32::MAX;

#[derive(Default)]
struct Store {
    ram: HashMap<Vec<u8>, (u32, Vec<u8>)>,
    disk: HashMap<Vec<u8>, Vec<u8>>,
    open: Vec<u8>,
    deaf: bool,
}

thread_local!(static STORE: RefCell<Store> = RefCell::default());

pub(super) fn on_disk(path: &[u8]) -> Option<Vec<u8>> {
    STORE.with(|s| s.borrow().disk.get(path).cloned())
}

/// The store answers nothing from here on.
pub(super) fn deafen() {
    STORE.with(|s| s.borrow_mut().deaf = true);
}

/// Power off and on: memory holds what the disk kept, made by nobody.
pub(super) fn restart() {
    STORE.with(|s| {
        let s = &mut *s.borrow_mut();
        s.ram = s.disk.iter().map(|(p, d)| (p.clone(), (NOBODY, d.clone()))).collect();
    });
}

fn named(body: &[u8]) -> Vec<u8> {
    body[5..5 + usize::from(body[4])].to_vec()
}

pub(super) fn call(op: u16, body: &[u8], rx: &mut [u8]) -> Answer {
    let me = mk_getpid();
    STORE.with(|s| {
        let s = &mut *s.borrow_mut();
        if s.deaf {
            return Answer::Silent;
        }
        match op {
            OP_OPEN => {
                s.open = named(body);
                let file = s.ram.entry(s.open.clone()).or_insert((me, Vec::new()));
                file.1.clear();
                rx[HDR_LEN + 4..HDR_LEN + 8].copy_from_slice(&FD.to_le_bytes());
                return Answer::Ok(HDR_LEN + 8);
            }
            OP_WRITE => {
                let Some(file) = s.ram.get_mut(&s.open) else { return Answer::Refused(ENOENT) };
                file.1.extend_from_slice(&body[8..]);
            }
            OP_UNLINK => {
                if s.ram.remove(&named(body)).is_none() {
                    return Answer::Refused(ENOENT);
                }
            }
            OP_STORE_PERSIST => match s.ram.get(&named(body)) {
                None => return Answer::Refused(ENOENT),
                Some((maker, _)) if *maker != me => return Answer::Refused(EACCES),
                Some((_, data)) => {
                    s.disk.insert(named(body), data.clone());
                }
            },
            OP_CLOSE | OP_MKDIR => {}
            other => panic!("a save asks for {other}"),
        }
        Answer::Ok(HDR_LEN + 4)
    })
}
