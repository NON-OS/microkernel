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

//! What a person or the machine has put on a step before it is drawn.

use nonos_wifi_client::{DriverStage, ScanNetwork};
use setup_screen_proofs::keep::INSTALL;
use setup_screen_proofs::render::screens::on_key;
use setup_screen_proofs::server::order::*;
use setup_screen_proofs::state::Context;

/// `text` typed on the step, one key at a time.
pub fn keys(c: &mut Context, text: &str) {
    for ch in text.chars() {
        let _ = on_key(c, ch as u32);
    }
}

fn network(ssid: &str, secured: bool) -> ScanNetwork {
    ScanNetwork::new(ssid.as_bytes(), 60, secured)
}

pub fn heard(c: &mut Context) {
    let names = ["Harbour", "Cafe Nord", "Workshop 5G", "Attic", "Library", ""];
    for (i, name) in names.into_iter().enumerate() {
        let name = if name.is_empty() { "Riverside-Library-Guest-Network5" } else { name };
        c.net.nets[i] = network(name, i != 1);
    }
    c.net.count = names.len();
    c.net.sel = 1;
    c.net.stage = Some(DriverStage::Ready);
}

/// The `code` of a join of the network with the longest name.
pub fn answer(c: &mut Context, code: i32) {
    heard(c);
    c.mode_confirmed = INSTALL;
    (c.net.result, c.net.tried) = (Some(code), c.net.nets[5]);
}

pub fn tiers(c: &mut Context, count: u8) {
    c.mode_confirmed = INSTALL;
    c.qwen.memory = Some(64 << 30);
    c.qwen.fit = (0..count.min(20)).collect();
}

pub fn answered(c: &mut Context) {
    c.step = NAME;
    keys(c, "satoshi");
    c.step = HOST;
    keys(c, "workbench");
    c.step = REVIEW;
    c.kbd_sel = 1;
    c.tz_off = 1;
    c.apps_present = 0xFF;
    c.net.joined = Some(network("Riverside-Library-Guest-Network5", true));
}

pub fn refused(c: &mut Context, which: u16) {
    c.unsaved = which;
    c.unsaved_told = true;
    c.lock.failed = true;
}
