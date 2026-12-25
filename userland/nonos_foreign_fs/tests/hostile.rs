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

//! Partition tables and FAT and exFAT volumes cut short, looping and
//! oversized (common/hostile.rs): a whole-drive structure that does not
//! add up refuses the drive at its first look, a folder or file deeper
//! down refuses itself, and nothing panics, asks for a sector past the end
//! or reads on without end. The fuzz corpus holds the same cases.

#[path = "common/hostile.rs"]
mod hostile;

use std::panic::{catch_unwind, AssertUnwindSafe};

use hostile::{cases, load, Case, Guard, Reach, BUDGET};
use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::fat::Fat;
use nonos_foreign_fs::look::{look, Format, Look};
use nonos_foreign_fs::part::Window;
use nonos_foreign_fs::FsError;

const IMAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/testimages");
const CORPUS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/corpus/volumes");

/// The images fuzz/fuzz_targets/images.rs loads, in the order the first
/// byte of a fuzz input picks.
const FUZZED: [&str; 9] = [
    "fat12",
    "fat16",
    "fat32",
    "exfat",
    "ext4_1k",
    "ext4_4k",
    "ntfs",
    "gpt_fat16_fat12",
    "mbr_fat32",
];

/// The fuzz input that makes `case` of its image: the image's number,
/// then each changed byte as a 32-bit offset and its value.
fn fuzz_input(case: &Case, image: &[u8]) -> Vec<u8> {
    let pick = FUZZED.iter().position(|n| *n == case.image).expect("a fuzzed image") as u8;
    let mut out = vec![pick];
    for (at, (&was, &now)) in image.iter().zip(&case.bytes).enumerate() {
        if was != now {
            out.extend_from_slice(&(at as u32).to_le_bytes());
            out.push(now);
        }
    }
    out
}

/// Every folder listed and the start of every file read, within the bounds
/// the fuzz walk keeps.
macro_rules! walk {
    ($v:expr) => {{
        let mut queue = vec![(String::from("/"), 0u32)];
        let mut seen = 0usize;
        while let Some((dir, depth)) = queue.pop() {
            let Ok(list) = $v.list(&dir) else { continue };
            for e in list {
                seen += 1;
                if seen > 256 {
                    break;
                }
                let path = format!("{}/{}", dir.trim_end_matches('/'), e.name);
                if e.dir && depth < 4 {
                    queue.push((path, depth + 1));
                } else if !e.dir {
                    let mut buf = vec![0u8; (e.size as usize).min(1 << 14)];
                    if let Ok(n) = $v.read(&path, 0, &mut buf) {
                        assert!(n <= buf.len(), "{path}: read past its buffer");
                    }
                }
            }
        }
    }};
}

/// The case's own refusal, on the volume its look found.
macro_rules! ask {
    ($v:expr, $reach:expr) => {{
        match $reach {
            Reach::List(path) => Some($v.list(path).map(|_| ())),
            Reach::Read(path, at) => Some($v.read(path, at, &mut [0u8; 512]).map(|_| ())),
            _ => None,
        }
    }};
}

/// What the case came to: its look, and the answer to its own question.
fn run(case: &Case, dev: &mut Guard) -> (Look, Option<Result<(), FsError>>) {
    let seen = look(&mut *dev);
    let Look::Volume(vol) = &seen else { return (seen, None) };
    let mut win = Window::new(&mut *dev, vol.first, vol.sectors).expect("its window");
    let asked = match vol.format {
        Format::Fat12 | Format::Fat16 | Format::Fat32 => {
            let mut v = Fat::mount(&mut win).expect("it mounted at its look");
            walk!(v);
            ask!(v, case.reach)
        }
        Format::ExFat => {
            let mut v = ExFat::mount(&mut win).expect("it mounted at its look");
            walk!(v);
            ask!(v, case.reach)
        }
        other => panic!("{}: a {other:?} volume", case.name),
    };
    (seen, asked)
}

#[test]
fn every_hostile_drive_is_refused_within_bounds() {
    let all = cases(IMAGES);
    assert!(all.len() >= 30, "{} cases", all.len());
    let mut wrong = Vec::new();
    for case in &all {
        let mut dev = Guard::new(case.bytes.clone());
        let got = catch_unwind(AssertUnwindSafe(|| run(case, &mut dev)));
        let Ok((seen, asked)) = got else {
            wrong.push(format!("{}: panicked", case.name));
            continue;
        };
        if dev.past_end > 0 {
            wrong.push(format!("{}: {} reads past the end", case.name, dev.past_end));
        }
        if dev.reads > BUDGET {
            wrong.push(format!("{}: still reading after {BUDGET} reads", case.name));
        }
        let held = matches!(
            (case.reach, &seen, &asked),
            (Reach::Look, Look::Unreadable(_), _)
                | (Reach::List(_) | Reach::Read(..), Look::Volume(_), Some(Err(_)))
                | (Reach::Bounded, _, _)
        );
        if !held {
            wrong.push(format!(
                "{}: wanted {:?}, got {seen:?} and {asked:?}",
                case.name, case.reach
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn each_sound_image_still_opens_and_reads() {
    for name in ["fat12", "fat16", "fat32", "exfat", "mbr_fat32", "gpt_fat16_fat12"] {
        let mut dev = Guard::new(load(IMAGES, name));
        let case = Case { name, image: name, bytes: Vec::new(), reach: Reach::Bounded };
        let (seen, _) = run(&case, &mut dev);
        assert!(matches!(seen, Look::Volume(_)), "{name}: {seen:?}");
        assert!(dev.reads < BUDGET / 10, "{name}: {} reads", dev.reads);
        assert_eq!(dev.past_end, 0, "{name}");
    }
}

/// Every case an image can be changed into without cutting it is a fuzz
/// input in the corpus, byte for byte. NONOS_CORPUS=write writes them.
#[test]
fn the_fuzz_corpus_holds_every_case() {
    let target = concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/fuzz_targets/images.rs");
    let text = std::fs::read_to_string(target).unwrap();
    let list = &text[text.find("IMAGES: [").unwrap()..];
    let named: Vec<&str> = list[..list.find("];").unwrap()].split('"').skip(1).step_by(2).collect();
    assert_eq!(named, FUZZED, "the images the fuzz target picks among");
    let write = std::env::var("NONOS_CORPUS").as_deref() == Ok("write");
    let mut wrong = Vec::new();
    for case in &cases(IMAGES) {
        let image = load(IMAGES, case.image);
        if case.bytes.len() != image.len() {
            continue;
        }
        let want = fuzz_input(case, &image);
        let path = format!("{CORPUS}/hostile-{}", case.name);
        if write {
            std::fs::write(&path, &want).unwrap();
        } else if std::fs::read(&path).ok().as_deref() != Some(&want[..]) {
            wrong.push(path);
        }
    }
    assert!(
        wrong.is_empty(),
        "stale or missing, NONOS_CORPUS=write makes them:\n{}",
        wrong.join("\n")
    );
}
