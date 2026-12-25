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

//! The camera driver over the configurations a hostile or broken
//! device might send (usb_msc_proofs/src/hostile_configs.rs): none panics
//! or walks on, and only what is there is bound.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::Duration;

use crate::hostile_configs::cases;
use nonos_uvc::camera;

/// `walk` over every case on another thread, given two seconds each: the
/// case and what came back, or why nothing did.
fn each<T: Send + 'static>(walk: fn(&[u8]) -> T) -> Vec<(&'static str, Result<T, String>)> {
    cases()
        .into_iter()
        .map(|case| {
            let (tx, rx) = mpsc::channel();
            let bytes = case.bytes.clone();
            std::thread::spawn(move || {
                let _ = tx.send(catch_unwind(AssertUnwindSafe(|| walk(&bytes))));
            });
            let got = match rx.recv_timeout(Duration::from_secs(2)) {
                Ok(Ok(v)) => Ok(v),
                Ok(Err(_)) => Err(format!("{}: panicked", case.name)),
                Err(_) => Err(format!("{}: still walking after 2 s", case.name)),
            };
            (case.name, got)
        })
        .collect()
}

#[test]
fn the_camera_driver_finds_no_camera_in_any() {
    let mut wrong = Vec::new();
    for (name, got) in each(|raw| camera(raw).is_some()) {
        match got {
            Ok(false) => {}
            Ok(true) => wrong.push(format!("{name}: a camera")),
            Err(why) => wrong.push(why),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
