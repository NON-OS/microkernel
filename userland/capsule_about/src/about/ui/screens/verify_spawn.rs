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

//! The capsules running now that the kernel proved before it started them.
//!
//! Read from the attestation registry each time the screen is drawn: the
//! entries the signed document's root folds. Each was admitted only after the
//! kernel checked its STARK proof at spawn, except one a publisher only
//! signed, which gets a dash and says so.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::{centre_top, left};

use crate::about::data::proofs::firmware::{firmware, programs};
use crate::about::data::verify::Attested;

use super::super::card::{self, titled};
use super::super::kv::row_h;
use super::super::metrics::metrics;
use super::super::mono::valid;
use super::verify_spawn_row::row;

const PID: fn(&Attested) -> u32 = |a| a.pid;

/* The program rows, at least one for the empty or refused message, and the
 * firmware entry's row under them when the registry lists it. */
pub fn height(list: Option<&[Attested]>) -> u32 {
    let (m, rh) = (metrics(), row_h());
    let rows = list
        .map_or(1, |l| programs(l, PID).count().max(1) + usize::from(firmware(l, PID).is_some()))
        as u32;
    card::overhead() + rh + rh * rows + m.card_foot
}

pub fn paint(fb: &mut PaintBuffer, y: i32, w: u32, list: Option<&[Attested]>) {
    let (m, rh, r, inner) = (metrics(), row_h(), roles(), card::inner(w));
    let top = titled(fb, 0, y, w, height(list), b"Proved at spawn");
    let note = "Running now. Each row says whether a STARK proof or a signature admitted it.";
    left(fb, m.card_pad, top + centre_top(0, rh, m.body_px), note, r.muted, m.body_px);
    let first = top + rh as i32;
    let at = |i: usize| first + (i as u32 * rh) as i32;
    let say = |fb: &mut PaintBuffer, msg: &[u8]| {
        left(fb, m.card_pad, first + centre_top(0, rh, m.body_px), valid(msg), r.muted, m.body_px);
    };
    let Some(l) = list else {
        /* A refusal is not an empty registry, and must not read as one. */
        say(fb, b"the kernel did not list them: reading the registry needs AttestRead");
        return;
    };
    let mut n = 0;
    for a in programs(l, PID) {
        row(fb, m.card_pad, at(n), inner, a);
        n += 1;
    }
    if n == 0 {
        say(fb, b"the registry lists no running capsule");
        n = 1;
    }
    if let Some(f) = firmware(l, PID) {
        super::verify_spawn_firmware::row(fb, m.card_pad, at(n), inner, f);
    }
}
