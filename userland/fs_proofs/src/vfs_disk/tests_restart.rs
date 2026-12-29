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

//! A kept file after a power off and a start: vfs lays it with no owner, so
//! neither the program that saved it nor Files may keep or remove it as it
//! lies. Files takes it over as keep.rs does, copied whole to a part beside
//! it and moved over it, and then removes it from the disk or keeps it again
//! for the person, from its own window or for the Editor; the next start
//! shows what was asked.

use nonos_libc::set_keeping;

use super::blk::load::{Load, Step};
use super::fixture::{image, install, Layout};
use super::run::load;
use crate::protocol::{decode_request, EACCES, HDR_LEN, OP_STORE_FORGET, OP_STORE_PERSIST};
use crate::store::Store;
use crate::vfs_handlers::store_forget::store_forget;
use crate::vfs_handlers::store_persist::store_persist;
use crate::vfs_store::OpenMode;

const NOTES: &str = "/home/nonos/notes.txt";
const PART: &str = "/home/nonos/.notes.txt.part";
const FILES: u32 = 21;
const EDITOR: u32 = 34;

/// The status of `op` on `path` as `pid` asks it.
fn ask(s: &mut Store, op: u16, path: &str, pid: u32) -> i32 {
    let payload = [&pid.to_le_bytes()[..], &[path.len() as u8], path.as_bytes()].concat();
    let len = (payload.len() as u32).to_le_bytes();
    let head = [&0x4E4F_5646u32.to_le_bytes()[..], &[1, 0], &op.to_le_bytes()];
    let b = [&head.concat()[..], &[0; 8], &len, &payload].concat();
    let req = decode_request(&b).expect("a well formed frame");
    let rx = match op {
        OP_STORE_PERSIST => store_persist(s, req, pid),
        _ => store_forget(s, req, pid),
    };
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"))
}

/// The store of a start after a power off: what the disk keeps, laid by vfs.
fn started() -> Store {
    let mut load = Load::begin().expect("a store");
    let staged = loop {
        match load.step_for(8) {
            Step::More => {}
            Step::Done(staged, 0) => break staged,
            Step::Done(_, refused) => panic!("{refused} refused"),
            Step::Failed(e) => panic!("load failed: {e:?}"),
        }
    };
    let mut s = Store::new();
    s.adopt_staged(staged);
    s.mkdir_all("/home/nonos", 0).expect("the home");
    s
}

/// Files takes the file at `NOTES` over: copied to its part, moved over it.
fn take_over(s: &mut Store) {
    let _ = s.unlink(PART);
    s.copy(NOTES, PART, false, FILES).expect("copied whole");
    s.rename(PART, NOTES).expect("moved over it");
}

/// Write `data` over the whole file at `path` as `pid`, as a save does.
fn save(s: &mut Store, path: &str, pid: u32, data: &[u8]) {
    let fd = s.open(path, pid, OpenMode::TRUNCATE).expect("opens to write");
    s.write(fd, pid, data).expect("written");
    s.close(fd, pid).expect("closed");
}

fn after_power_off() -> Vec<(String, Vec<u8>)> {
    load().expect("the store loads")
}

fn kept_before(data: &[u8]) {
    install(&image(&[(NOTES, data)], Layout::Installer));
}

#[test]
fn after_a_start_files_takes_a_kept_file_over_and_removes_it_from_the_disk() {
    set_keeping(true);
    kept_before(b"kept on the boot before");
    let mut s = started();
    assert_eq!(ask(&mut s, OP_STORE_FORGET, NOTES, FILES), EACCES, "as it lies, no one's");
    take_over(&mut s);
    assert_eq!(ask(&mut s, OP_STORE_FORGET, NOTES, FILES), 0);
    assert!(after_power_off().is_empty(), "gone at the next start");
    set_keeping(false);
}

#[test]
fn after_a_start_a_kept_file_saved_again_is_kept_again_whole() {
    set_keeping(true);
    kept_before(b"first");
    let mut s = started();
    take_over(&mut s);
    save(&mut s, NOTES, FILES, b"saved again after the start, and longer");
    assert_eq!(ask(&mut s, OP_STORE_PERSIST, NOTES, FILES), 0);
    let kept = after_power_off();
    assert_eq!(kept, [(String::from(NOTES), b"saved again after the start, and longer".to_vec())]);
    set_keeping(false);
}

#[test]
fn after_a_start_the_editors_save_is_kept_by_files_for_it() {
    set_keeping(true);
    kept_before(b"first");
    let mut s = started();
    // The Editor saves over the file it opened; the store keeps it as it was
    // laid, and only its maker may keep it, so the Editor asks Files.
    save(&mut s, NOTES, EDITOR, b"the Editor's words");
    assert_eq!(ask(&mut s, OP_STORE_PERSIST, NOTES, EDITOR), EACCES);
    take_over(&mut s);
    assert_eq!(ask(&mut s, OP_STORE_PERSIST, NOTES, FILES), 0);
    assert_eq!(after_power_off(), [(String::from(NOTES), b"the Editor's words".to_vec())]);
    set_keeping(false);
}
