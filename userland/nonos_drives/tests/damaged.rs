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

//! A stick whose FAT volume is damaged where only a read through it finds
//! it: two files on the same space, or a folder inside itself. Each opens
//! read-only with a line that names the damage in plain words, offers no
//! write, and is never written.

#[path = "common/fake.rs"]
mod fake;
use fake::FakeStick;
use nonos_drives::access::{Access, ReadOnly};
use nonos_drives::words::note;
use nonos_drives::{Shown, Watch, POLL_MS};
use nonos_foreign_fs::check::Damage;

const IMAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../nonos_foreign_fs/testimages");
const SECTOR: usize = 512;
const FILL: u64 = 1 << 63;

/// A test image of nonos_foreign_fs, from its sparse file.
fn load(name: &str) -> Vec<u8> {
    let raw = std::fs::read(format!("{IMAGES}/{name}.sparse")).expect("the image");
    let le = |at: usize| u64::from_le_bytes(raw[at..at + 8].try_into().unwrap());
    let mut bytes = vec![0u8; le(8) as usize * SECTOR];
    let mut at = 16;
    while at < raw.len() {
        let lba = (le(at) & !FILL) as usize;
        let sector = &mut bytes[lba * SECTOR..(lba + 1) * SECTOR];
        if le(at) & FILL != 0 {
            sector.fill(raw[at + 8]);
            at += 9;
        } else {
            sector.copy_from_slice(&raw[at + 8..at + 8 + SECTOR]);
            at += 8 + SECTOR;
        }
    }
    bytes
}

fn short(b: &[u8], name: &[u8; 11]) -> usize {
    (0..b.len() / 32)
        .map(|k| k * 32)
        .find(|&at| &b[at..at + 11] == name && b[at + 11] & 0x0F != 0x0F)
        .expect("the entry")
}

fn first_of(b: &[u8], at: usize) -> [u8; 4] {
    [b[at + 20], b[at + 21], b[at + 26], b[at + 27]]
}

fn set_first(b: &mut [u8], at: usize, f: [u8; 4]) {
    (b[at + 20], b[at + 21], b[at + 26], b[at + 27]) = (f[0], f[1], f[2], f[3]);
}

fn shown(bytes: Vec<u8>) -> (Access, String, Option<u32>, u32) {
    let mut s = FakeStick::new(bytes);
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    let Shown::Drive(d) = w.shown() else { panic!("{:?}", w.shown()) };
    (d.access, note(w.shown()).unwrap_or_default(), w.writable(), s.writes)
}

#[test]
fn damage_a_read_through_finds_opens_read_only_in_plain_words() {
    let mut shared = load("fat32");
    let a = first_of(&shared, short(&shared, b"HELLO   TXT"));
    let b = short(&shared, b"LOWER   TXT");
    set_first(&mut shared, b, a);
    let mut looped = load("fat32");
    let parent = first_of(&looped, short(&looped, b"DIR        "));
    let sub = short(&looped, b"SUB        ");
    set_first(&mut looped, sub, parent);
    for (bytes, damage, words) in [
        (shared, Damage::Shared, "two of its files use the same space"),
        (looped, Damage::FolderLoop, "a folder on it contains itself"),
    ] {
        let (access, line, writable, writes) = shown(bytes);
        assert_eq!(access, Access::ReadOnly(ReadOnly::Damaged(damage)));
        assert_eq!(
            line,
            format!(
                "This drive is damaged: {words}. It opens read-only, so nothing on it is \
                 changed; repair it on another computer"
            )
        );
        assert_eq!((writable, writes), (None, 0), "{words}");
    }
}

#[test]
fn a_sound_stick_still_opens_for_writing() {
    let (access, line, writable, _) = shown(load("fat32"));
    assert_eq!((access, line), (Access::ReadWrite, String::new()));
    assert!(writable.is_some());
}

#[test]
fn a_damaged_stick_swapped_for_a_sound_one_opens_for_writing() {
    let mut bytes = load("fat32");
    let a = first_of(&bytes, short(&bytes, b"HELLO   TXT"));
    let b = short(&bytes, b"LOWER   TXT");
    set_first(&mut bytes, b, a);
    let mut s = FakeStick::new(bytes);
    let mut w = Watch::new(true);
    w.tick(0, &mut s);
    assert_eq!(w.writable(), None);
    s.swap(load("fat32"));
    w.tick(POLL_MS, &mut s);
    assert!(w.writable().is_some(), "{:?}", w.shown());
    assert_eq!(s.writes, 0);
}
