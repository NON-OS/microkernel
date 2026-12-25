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

//! The stick driver over configurations a hostile or broken device might
//! send (hostile_configs.rs): each that is not a stick comes to the stage
//! of a device that is not one, which the drive service says as "This
//! device isn't supported" (nonos_drives words.rs); none
//! panics or reads on; a configuration bound binds only the pipes it
//! holds. The fuzz corpus of `usb_msc` holds each as an input.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::Duration;

use nonos_drives::words::{stage_note, OTHER_DEVICE};
use nonos_uas::uas_pipes;

use crate::descriptors::parse_config;
use crate::hostile_configs::{cases, Case, READ_CAP};
use crate::protocol::MAX_BINDINGS;
use crate::scan::report::{first_interface, Stage};

/// The configurations the stick driver takes: by BOT, or by UAS where its
/// port is fast enough.
const STICKS: [&str; 2] = ["good-bot-stick", "good-uas-stick"];

/// The fuzz input of the `usb_msc` target for `case`: four knob bytes,
/// then the configuration.
fn fuzz_input(case: &Case) -> Vec<u8> {
    let mut out = vec![0u8; 4];
    out.extend(&case.bytes);
    out
}

/// What the driver makes of `bytes` as configure.rs reads them, whatever
/// the port's speed: taken, by UAS or by Bulk-Only, or the stage of a
/// device that is not a stick and its first interface.
fn verdict(bytes: &[u8]) -> Result<(), (Stage, u32)> {
    let desc = &bytes[..bytes.len().min(READ_CAP)];
    if uas_pipes(desc).is_some() {
        return Ok(());
    }
    match parse_config(desc) {
        Ok(p) => {
            assert!((1..=MAX_BINDINGS).contains(&p.count));
            for b in &p.bindings[..p.count] {
                assert!(b.bulk_in & 0x80 != 0 && b.bulk_out & 0x80 == 0 && b.bulk_out != 0);
            }
            Ok(())
        }
        Err(_) => Err((Stage::NotStorage, first_interface(desc))),
    }
}

/// The verdict on another thread, given two seconds: a walk that went
/// round for ever would not come back.
fn bounded(case: &Case) -> Result<Result<(), (Stage, u32)>, String> {
    let (tx, rx) = mpsc::channel();
    let bytes = case.bytes.clone();
    std::thread::spawn(move || {
        let _ = tx.send(catch_unwind(AssertUnwindSafe(|| verdict(&bytes))));
    });
    match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(_)) => Err(format!("{}: panicked", case.name)),
        Err(_) => Err(format!("{}: still walking after 2 s", case.name)),
    }
}

#[test]
fn every_hostile_configuration_is_refused_as_not_supported() {
    let all = cases();
    assert!(all.len() >= 30, "{} cases", all.len());
    let mut wrong = Vec::new();
    for case in &all {
        match (bounded(case), STICKS.contains(&case.name)) {
            (Err(why), _) => wrong.push(why),
            (Ok(Ok(())), true) => {}
            (Ok(Err((stage, _))), false) => {
                assert_eq!(stage_note(stage as u8), Some(OTHER_DEVICE), "{}", case.name);
            }
            (Ok(got), want) => wrong.push(format!("{}: a stick {want}, got {got:?}", case.name)),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_device_of_another_class_names_its_class_on_the_log() {
    for case in cases().iter().filter(|c| c.name.starts_with("class-")) {
        let Ok(Err((_, class))) = bounded(case) else { panic!("{}", case.name) };
        let first = &case.bytes[9..18];
        assert_eq!(class, u32::from_be_bytes([0, first[5], first[6], first[7]]), "{}", case.name);
    }
}

#[test]
fn only_the_device_that_is_not_a_stick_is_said_unsupported() {
    use Stage::*;
    for stage in [
        NoXhci, NoPort, Busy, Address, Config, Configure, NotReady, Capacity, Bound, Gone,
        NoMedium, Other, Changed, Unflushed,
    ] {
        assert_eq!(stage_note(stage as u8), None, "{stage:?}");
    }
    assert_eq!(stage_note(NotStorage as u8), Some("This device isn't supported"));
}

/// Each case is an input of the `usb_msc` fuzz target, byte for byte.
/// NONOS_CORPUS=write writes them.
#[test]
fn the_fuzz_corpus_holds_every_case() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/corpus/usb_msc");
    let write = std::env::var("NONOS_CORPUS").as_deref() == Ok("write");
    if write {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut wrong = Vec::new();
    for case in cases() {
        let (path, want) = (format!("{dir}/hostile-{}", case.name), fuzz_input(&case));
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
