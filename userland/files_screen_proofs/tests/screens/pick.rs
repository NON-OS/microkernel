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

//! A pick in the Files window: a program in front asks, the window comes to a
//! folder and its footer names that program as the kernel does; Enter on a
//! file picks it and never opens it, a folder still opens, Esc says no, a
//! save onto a file already there asks first, and the footer's buttons do
//! what the keys do, at 1280x720 as at any size.

use std::collections::BTreeMap;

use files_screen_proofs::fm::event_open::open_selected;
use files_screen_proofs::fm::layout_measure::measure;
use files_screen_proofs::fm::paint::paint;
use files_screen_proofs::fm::pick::{
    act, chose, heard, key, words, Act, KEPT, KEPT_ON_DISK, PICKED, SAID_NO, SAVING,
};
use files_screen_proofs::fm::pick_foot::{button_at, foot};
use files_screen_proofs::fm::screen::Screen;
use files_screen_proofs::fm::state::{Mode, State};
use nonos_app_skeleton::{InputEvent, InputKind, PaintBuffer, KEY_ENTER, KEY_ESC, MOD_CTRL};
use nonos_pick_wire::*;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::widgets::text;

use crate::states;

/// Files by path, the copies a power off keeps, and the status a keep is
/// refused with.
#[derive(Default)]
struct Folders(BTreeMap<String, Vec<u8>>, BTreeMap<String, Vec<u8>>, Option<u8>);

impl Store for Folders {
    fn read(&mut self, path: &str, offset: u64, max: usize) -> Result<Vec<u8>, StoreFailed> {
        let f = self.0.get(path).ok_or(StoreFailed)?;
        let at = (offset as usize).min(f.len());
        Ok(f[at..(at + max).min(f.len())].to_vec())
    }
    fn exists(&mut self, path: &str) -> bool {
        self.0.contains_key(path)
    }
    fn create(&mut self, path: &str) -> Result<(), StoreFailed> {
        self.0.insert(path.into(), Vec::new()).map_or(Ok(()), |_| Err(StoreFailed))
    }
    fn append(&mut self, path: &str, data: &[u8]) -> Result<(), StoreFailed> {
        self.0.get_mut(path).ok_or(StoreFailed)?.extend_from_slice(data);
        Ok(())
    }
    fn remove(&mut self, path: &str) {
        self.0.remove(path);
    }
    fn finish(&mut self, part: &str, path: &str) -> Result<(), StoreFailed> {
        let b = self.0.remove(part).ok_or(StoreFailed)?;
        self.0.insert(path.into(), b);
        Ok(())
    }
    fn keep(&mut self, path: &str) -> Result<(), u8> {
        if let Some(status) = self.2 {
            return Err(status);
        }
        let b = self.0.get(path).ok_or(E_IO)?.clone();
        self.1.insert(path.into(), b);
        Ok(())
    }
}

const ASKER: Sender<'static> = Sender { group: 40, in_front: true, name: "app.simplex" };

fn ask(s: &mut State, store: &mut Folders, op: u8, body: &[u8]) -> u8 {
    let r = heard(s, &ASKER, &pick_frame(op, 0, body).unwrap(), 1_000, store);
    pick_decode(&r).unwrap().status
}

fn state_of_pick(s: &mut State, store: &mut Folders) -> (u8, Option<(u64, String)>) {
    let r = heard(s, &ASKER, &pick_frame(STATE, 0, &[]).unwrap(), 1_100, store);
    let f = pick_decode(&r).unwrap();
    let chosen = state_of(f.body).flatten().map(|(n, name)| (n, String::from(name)));
    (f.status, chosen)
}

fn press(code: u32, flags: u16) -> InputEvent {
    let (x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0);
    InputEvent { kind: InputKind::KeyDown, flags, code, x, y, delta_x, delta_y, timestamp_ns }
}

fn at(s: &mut State, label: &str) {
    s.cursor = s.entries.iter().position(|e| e.label == label).expect(label);
}

#[test]
fn an_ask_brings_files_to_a_folder_and_names_the_asker_as_the_kernel_does() {
    let mut s = states::home();
    let mut store = Folders::default();
    assert_eq!(ask(&mut s, &mut store, ASK_OPEN, &ask_open_body(25 << 20)), P_OK);
    assert!(matches!(s.screen, Screen::Browse) && matches!(s.mode, Mode::Browse));
    let (said, acts) = words(&s).unwrap();
    assert_eq!(said, "app.simplex asks for a file of up to 25.0M: Enter picks it, Esc says no");
    assert_eq!(acts, [Act::Pick, Act::SayNo]);
    let behind = Sender { in_front: false, group: 41, name: "x" };
    let r = heard(
        &mut s,
        &behind,
        &pick_frame(ASK_OPEN, 0, &ask_open_body(1)).unwrap(),
        1_000,
        &mut store,
    );
    assert_eq!(pick_decode(&r).unwrap().status, E_BUSY, "one pick at a time");
}

#[test]
fn enter_on_a_file_picks_it_for_the_asker_and_a_folder_still_opens() {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    ask(&mut s, &mut store, ASK_OPEN, &ask_open_body(1 << 20));
    at(&mut s, "Letters/");
    let folder = s.entries[s.cursor].clone();
    assert!(chose(&mut s, &folder).is_none(), "a folder opens as ever");
    at(&mut s, "notes.md");
    open_selected(&mut s);
    assert_eq!(s.status, PICKED);
    assert_eq!(state_of_pick(&mut s, &mut store), (P_OK, Some((2_150, "notes.md".into()))));
    assert!(words(&s).is_none(), "the footer is the window's own again");
    at(&mut s, "report-q3.pdf");
    let mut s2 = states::documents_list();
    ask(&mut s2, &mut store, ASK_OPEN, &ask_open_body(1_000));
    at(&mut s2, "report-q3.pdf");
    open_selected(&mut s2);
    assert_eq!(s2.status, says(E_SIZE).as_bytes(), "larger than the asker takes");
    assert!(words(&s2).is_some(), "the person may pick another");
}

#[test]
fn esc_says_no_and_the_asker_is_told_once() {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    ask(&mut s, &mut store, ASK_OPEN, &ask_open_body(9));
    let esc = key(&s, &press(KEY_ESC, 0)).unwrap();
    assert_eq!(esc, Act::SayNo);
    act(&mut s, esc, &mut store);
    assert_eq!(s.status, SAID_NO);
    assert_eq!(state_of_pick(&mut s, &mut store).0, E_REFUSED);
    assert_eq!(state_of_pick(&mut s, &mut store).0, E_NOPICK);
    assert_eq!(key(&s, &press(KEY_ESC, 0)), None, "Esc is Files' own again");
}

#[test]
fn a_key_in_another_mode_is_left_to_that_mode() {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    ask(&mut s, &mut store, ASK_OPEN, &ask_open_body(9));
    s.mode = Mode::Filter;
    assert_eq!(key(&s, &press(KEY_ESC, 0)), None);
    s.mode = Mode::Browse;
    assert_eq!(key(&s, &press(b'j' as u32, 0)), None, "moving is Files' own");
}

#[test]
fn a_save_onto_a_file_already_there_asks_and_only_enter_writes_over_it() {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    store.0.insert("/Documents/notes.md".into(), b"old".to_vec());
    assert_eq!(ask(&mut s, &mut store, ASK_SAVE, &ask_save_body(3, "notes.md").unwrap()), P_OK);
    let (said, _) = words(&s).unwrap();
    assert_eq!(said, "app.simplex saves notes.md (3): Ctrl+Enter saves here, Esc says no");
    assert_eq!(key(&s, &press(KEY_ENTER, 0)), None, "plain Enter moves through folders");
    let here = key(&s, &press(KEY_ENTER, MOD_CTRL)).unwrap();
    act(&mut s, here, &mut store);
    let (said, acts) = words(&s).unwrap();
    assert_eq!(said, "notes.md is already here: Enter writes over it, Esc keeps it");
    assert_eq!(acts, [Act::WriteOver, Act::Keep]);
    let keep = key(&s, &press(KEY_ESC, 0)).unwrap();
    act(&mut s, keep, &mut store);
    assert_eq!((s.status, s.pick.asking), (KEPT, false));
    assert!(words(&s).is_some(), "the pick waits on");
    act(&mut s, Act::SaveHere, &mut store);
    let over = key(&s, &press(KEY_ENTER, 0)).unwrap();
    act(&mut s, over, &mut store);
    assert_eq!(s.status, SAVING);
    assert_eq!(store.0["/Documents/notes.md"], b"old", "nothing written over before the last byte");
    let w = heard(
        &mut s,
        &ASKER,
        &pick_frame(WRITE, 0, &write_body(0, b"new").unwrap()).unwrap(),
        1_200,
        &mut store,
    );
    assert_eq!(pick_decode(&w).unwrap().status, P_OK);
    assert_eq!(store.0["/Documents/notes.md"], b"new");
}

/// The window at 1280x720 with a pick waiting, painted, and its footer.
fn painted(name: &str) -> State {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    ask(&mut s, &mut store, ASK_SAVE, &ask_save_body(4096, name).unwrap());
    let (w, h) = (1280, 720);
    (s.win_w, s.win_h) = (w, h);
    measure(&mut s, h);
    let mut px = vec![0u32; (w * h) as usize];
    paint(&s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    s
}

#[test]
fn the_buttons_do_what_the_keys_do_and_long_names_fit_the_footer() {
    let s = painted("گزارش سفر به شیراز 🎉 نسخه نهایی.pdf");
    let f = foot(&s, s.win_w, s.win_h).unwrap();
    for &(act, r) in &f.buttons {
        let (x, y) = ((r.x + r.w / 2) as i32, (r.y + r.h / 2) as i32);
        assert_eq!(button_at(&s, x, y), Some(act));
        assert!(r.x + r.w <= s.win_w && r.y + r.h <= s.win_h, "{act:?} on the window");
    }
    let acts: Vec<Act> = f.buttons.iter().map(|b| b.0).collect();
    assert_eq!(acts, [Act::SaveHere, Act::SayNo]);
    assert_eq!(button_at(&s, 5, 5), None);
    let px = files_screen_proofs::fm::layout::font(files_screen_proofs::fm::layout::FOOT_PX);
    let bottom = f.y + f.lines.len() as u32 * line_height(px).max(0) as u32;
    let first = f.buttons[0].1;
    for words in &f.lines {
        let beside = f.x + text::width(words, px) <= first.x;
        assert!(beside || bottom <= first.y, "the words stop before the buttons or above them");
    }
    assert!(bottom <= s.win_h);
}

const EDITOR: Sender<'static> = Sender { group: 52, in_front: true, name: "app.text_editor" };
const NOTES: &str = "/Documents/notes.md";

fn keep_asked(s: &mut State, store: &mut Folders) -> u8 {
    let frame = pick_frame(ASK_KEEP, 0, &ask_keep_body(NOTES).unwrap()).unwrap();
    pick_decode(&heard(s, &EDITOR, &frame, 1_000, store)).unwrap().status
}

fn keep_state(s: &mut State, store: &mut Folders) -> (u8, bool) {
    let r = heard(s, &EDITOR, &pick_frame(STATE, 0, &[]).unwrap(), 1_100, store);
    let f = pick_decode(&r).unwrap();
    (f.status, kept_of(f.body))
}

#[test]
fn a_keep_ask_names_the_asker_and_the_whole_path_and_enter_keeps_it() {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    store.0.insert(NOTES.into(), b"saved in the Editor".to_vec());
    assert_eq!(keep_asked(&mut s, &mut store), P_OK);
    let (said, acts) = words(&s).unwrap();
    assert_eq!(
        said,
        "app.text_editor asks to keep /Documents/notes.md after power off: Enter keeps it, Esc says no"
    );
    assert_eq!(acts, [Act::KeepFile, Act::SayNo]);
    at(&mut s, "notes.md");
    let entry = s.entries[s.cursor].clone();
    assert!(chose(&mut s, &entry).is_none(), "a click on a file picks nothing for a keep");
    assert!(store.1.is_empty(), "nothing is kept before the person says yes");
    assert_eq!(keep_state(&mut s, &mut store), (P_OK, false), "still waiting");
    let yes = key(&s, &press(KEY_ENTER, 0)).unwrap();
    assert_eq!(yes, Act::KeepFile);
    act(&mut s, yes, &mut store);
    assert_eq!(s.status, KEPT_ON_DISK);
    assert_eq!(store.1[NOTES], b"saved in the Editor");
    assert_eq!(keep_state(&mut s, &mut store), (P_OK, true));
    assert!(words(&s).is_none(), "the footer is the window's own again");
}

#[test]
fn esc_keeps_nothing_and_a_full_disk_is_said_to_both() {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    store.0.insert(NOTES.into(), b"x".to_vec());
    keep_asked(&mut s, &mut store);
    let no = key(&s, &press(KEY_ESC, 0)).unwrap();
    act(&mut s, no, &mut store);
    assert_eq!(keep_state(&mut s, &mut store).0, E_REFUSED);
    assert!(store.1.is_empty());
    store.2 = Some(E_FULL);
    keep_asked(&mut s, &mut store);
    act(&mut s, Act::KeepFile, &mut store);
    assert_eq!(s.status, says(E_FULL).as_bytes());
    assert_eq!(keep_state(&mut s, &mut store), (E_FULL, false));
    assert!(store.1.is_empty());
}

#[test]
fn the_keep_buttons_do_what_the_keys_do() {
    let mut s = states::documents_list();
    let mut store = Folders::default();
    keep_asked(&mut s, &mut store);
    let (w, h) = (1280, 720);
    (s.win_w, s.win_h) = (w, h);
    measure(&mut s, h);
    let f = foot(&s, w, h).unwrap();
    let acts: Vec<Act> = f.buttons.iter().map(|b| b.0).collect();
    assert_eq!(acts, [Act::KeepFile, Act::SayNo]);
    for &(act, r) in &f.buttons {
        assert_eq!(button_at(&s, (r.x + r.w / 2) as i32, (r.y + r.h / 2) as i32), Some(act));
    }
}
