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

//! The HID driver over the configurations a hostile or broken
//! device might send (usb_msc_proofs/src/hostile_configs.rs): none panics
//! or walks on, and only what is there is bound.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::Duration;

use crate::descriptors::config::is_hub;
use crate::descriptors::hid_bindings;
use crate::hostile_configs::cases;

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

/// What the HID driver binds of a configuration: its interrupt IN
/// endpoints, and whether it is a hub to bring up rather than bind.
fn hid(raw: &[u8]) -> (usize, bool) {
    (hid_bindings(raw).map_or(0, |b| b.len()), is_hub(raw))
}

#[test]
fn the_hid_driver_binds_only_the_hid_and_hub_interfaces_there() {
    let mut wrong = Vec::new();
    for (name, got) in each(hid) {
        let want = (
            matches!(name, "class-hid-keyboard" | "hid-interfaces-to-the-cap"),
            name == "class-hub",
        );
        match got {
            Ok((bound, hub)) if (bound > 0, hub) == want => {}
            Ok(got) => wrong.push(format!("{name}: bound and hub {got:?}, wanted {want:?}")),
            Err(why) => wrong.push(why),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
