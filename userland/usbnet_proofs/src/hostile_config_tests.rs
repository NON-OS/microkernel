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

//! The USB network driver over the configurations a hostile or broken
//! device might send (usb_msc_proofs/src/hostile_configs.rs): none panics
//! or walks on, and only what is there is bound.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::Duration;

use crate::desc::{interfaces, notify_ep, union_data, walk};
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

/// Every record the network driver walks, the interfaces it reads, and the
/// first interface's notification endpoint and union.
fn net(raw: &[u8]) -> (usize, usize, usize) {
    let records: Vec<usize> = walk(raw).map(|d| d.len()).collect();
    assert!(records.iter().all(|&n| n >= 2), "a record under two bytes");
    let _ = (notify_ep(raw, 0), union_data(raw, 0));
    (records.len(), records.iter().sum(), interfaces(raw).len())
}

#[test]
fn the_network_driver_walks_each_within_its_bytes() {
    let all = cases();
    let mut wrong = Vec::new();
    for ((name, got), case) in each(net).into_iter().zip(&all) {
        match got {
            Ok((_, bytes, _)) if bytes <= case.bytes.len() => {}
            Ok(got) => wrong.push(format!("{name}: {got:?} over {} bytes", case.bytes.len())),
            Err(why) => wrong.push(why),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
