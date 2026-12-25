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

//! The hub driver over the configurations a hostile or broken
//! device might send (usb_msc_proofs/src/hostile_configs.rs): none panics
//! or walks on, and only what is there is bound.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::Duration;

use crate::hostile_configs::cases;
use nonos_usb_hub::status_endpoint;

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
fn the_hub_driver_polls_only_a_hub_interfaces_status_endpoint() {
    let mut wrong = Vec::new();
    for (name, got) in each(|raw| status_endpoint(raw).map(|e| (e.address, e.max_packet))) {
        match got {
            Ok(Some((0x81, 1))) if name == "class-hub" => {}
            Ok(None) if name != "class-hub" => {}
            Ok(got) => wrong.push(format!("{name}: {got:?}")),
            Err(why) => wrong.push(why),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
