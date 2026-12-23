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

//! The encrypted backup screen and its flow: the form empty, filled, and
//! refused for a short password; the key being made; saved; and stopped
//! because the file read back held other words. The keyring's answers
//! are handed to the flow here, with a disk of the test's own.

use std::collections::BTreeMap;

use nonos_app_skeleton::{KEY_BACKSPACE, KEY_ESC};
use nonos_backup::disk::{Disk, PART, PATH};
use nonos_backup::job::Done;
use wallet_screen_proofs::wallet::backup::flow::{answered, Step};
use wallet_screen_proofs::wallet::backup::Flow;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_BACKUP, VIEW_SETTINGS, WORDS_HELD};

use crate::side_keys::{click, column, key, presses};
use crate::side_states::{opened, routed};

const PASSWORD: &str = "correct horse battery";

pub fn form() -> State {
    let mut s = routed(opened(VIEW_BACKUP));
    s.acct.words = WORDS_HELD;
    s
}

pub fn filled() -> State {
    let mut s = form();
    s.backup.password = PASSWORD.into();
    s.backup.again = PASSWORD.into();
    s.backup.focus = 1;
    s
}

/// Save pressed with eleven characters: refused here, nothing asked.
pub fn short() -> State {
    let mut s = form();
    s.backup.password = "eleven char".into();
    s.backup.again = "eleven char".into();
    click(&mut s, Press::Footer(0));
    s
}

pub fn making() -> State {
    let mut s = filled();
    s.backup.step = Step::Making;
    s.backup.since_ms = 8_049_000 - 3_000;
    s
}

pub fn saved() -> State {
    let mut s = form();
    s.backup.step = Step::Saved;
    s
}

/// "Check it now" pressed after a save, and the password typed again.
pub fn retype() -> State {
    let mut s = saved();
    click(&mut s, Press::Footer(3));
    PASSWORD.chars().for_each(|c| s.backup.typed(c));
    s
}

pub fn opens() -> State {
    let mut s = retype();
    s.backup.step = Step::Reopening;
    answered(&mut s.backup, Done::Same, &mut Mem::default());
    s
}

/// The saved file opened again: only the wallet's own words are "opens",
/// a refusal lets the person type again, and nothing touches the disk.
pub fn check_again() {
    let s = opens();
    assert!(s.backup.step == Step::Opens && s.backup.password.is_empty());
    for (done, word) in [
        (Done::Refused(nonos_backup::Refused::Locked), "password is wrong"),
        (Done::Other, "other words"),
        (Done::Failed, "could not be read"),
    ] {
        let mut s = retype();
        s.backup.step = Step::Reopening;
        let mut disk = Mem::default();
        assert_eq!(answered(&mut s.backup, done, &mut disk), None);
        assert!(s.backup.said.unwrap().contains(word), "{word}");
        assert!(s.backup.step == Step::Retype && s.backup.password.is_empty());
        assert!(disk.files.is_empty() && disk.kept.is_empty());
    }
    /* No disk answers here: it is said, and nothing is called checked. */
    let mut s = retype();
    click(&mut s, Press::Footer(0));
    assert!(s.backup.step == Step::Retype && s.backup.said.is_some());
}

/// The file read back held other words than the wallet's.
pub fn other() -> State {
    let mut s = filled();
    s.backup.step = Step::Checking;
    answered(&mut s.backup, Done::Other, &mut Mem::default());
    s
}

#[derive(Default)]
struct Mem {
    files: BTreeMap<Vec<u8>, Vec<u8>>,
    kept: Vec<Vec<u8>>,
    refuse_keep: bool,
}

impl Disk for Mem {
    fn write(&mut self, path: &[u8], data: &[u8]) -> bool {
        self.files.insert(path.to_vec(), data.to_vec());
        true
    }
    fn keep(&mut self, path: &[u8]) -> bool {
        self.kept.push(path.to_vec());
        !self.refuse_keep
    }
    fn read(&mut self, path: &[u8]) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }
    fn rename(&mut self, from: &[u8], to: &[u8]) -> bool {
        let d = self.files.remove(from);
        d.map(|d| self.files.insert(to.to_vec(), d)).is_some()
    }
}

fn flow(step: Step) -> Flow {
    Flow { step, password: PASSWORD.into(), again: PASSWORD.into(), ..Flow::default() }
}

/// The file the keyring made is written, kept and read back, and what was
/// read is handed to be opened; a check holding the wallet's words names
/// it the backup; every end wipes the passwords.
pub fn backup_flow() {
    let mut disk = Mem::default();
    let mut f = flow(Step::Making);
    let back = answered(&mut f, Done::File(vec![1, 2, 3]), &mut disk);
    assert_eq!((back, f.step), (Some(vec![1, 2, 3]), Step::Checking));
    assert_eq!(disk.kept, [PART.to_vec()], "written beside the old backup and kept");
    assert!(!f.password.is_empty(), "kept for the check");
    assert_eq!(answered(&mut f, Done::Same, &mut disk), None);
    assert_eq!(f.step, Step::Saved);
    assert_eq!(disk.files.get(PATH), Some(&vec![1, 2, 3]), "named the backup only now");
    assert!(f.password.is_empty() && f.again.is_empty(), "wiped once saved");
    let mut f = flow(Step::Making);
    let mut full = Mem { refuse_keep: true, ..Mem::default() };
    assert_eq!(answered(&mut f, Done::File(vec![9]), &mut full), None);
    assert!(matches!(f.step, Step::Stopped(_)) && f.password.is_empty());
    let mut f = flow(Step::Checking);
    answered(&mut f, Done::Refused(nonos_backup::Refused::Locked), &mut Mem::default());
    assert!(matches!(f.step, Step::Stopped(w) if w.contains("password")) && f.again.is_empty());
    let mut f = flow(Step::Form);
    assert_eq!(answered(&mut f, Done::Same, &mut Mem::default()), None);
    assert_eq!(f.step, Step::Form, "an answer nobody waits for changes nothing");
}

/// The form by keyboard and pointer: Save only once both are typed, a short
/// password refused before the keyring is asked, Esc and the lock leaving
/// the passwords wiped.
pub fn backup_presses() {
    let col = column(Side::Private);
    let fields = [Press::Field(0), Press::Field(1)];
    assert_eq!(presses(&form()), [col.clone(), fields.to_vec()].concat(), "nothing to save");
    let save = [Press::Field(0), Press::Field(1), Press::Footer(0)];
    assert_eq!(presses(&filled()), [col.clone(), save.to_vec()].concat());
    let s = short();
    let said = s.backup.said.unwrap_or("");
    assert!(s.backup.step == Step::Form && said.contains("12 characters"), "refused here");
    assert!(!presses(&making()).contains(&Press::Footer(0)), "one file at a time");
    let mut s = form();
    for c in "pass word".chars() {
        key(&mut s, c as u32);
    }
    key(&mut s, KEY_BACKSPACE);
    assert_eq!(s.backup.password, "pass wor");
    key(&mut s, KEY_ESC);
    assert_eq!((s.view, s.backup.password.as_str()), (VIEW_SETTINGS, ""), "left, wiped");
    let mut s = filled();
    wallet_screen_proofs::wallet::event::lock(&mut s);
    assert!(s.backup.password.is_empty() && s.backup.again.is_empty(), "wiped at the lock");
}
