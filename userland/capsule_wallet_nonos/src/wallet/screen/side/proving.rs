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

//! What the shield does for this wallet now, and for how long: the proof of
//! a payment made on this computer, as far as the prover says it has come,
//! or a reading. Nothing is signed or sent while it runs.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;
use shield_wire::{OP_POOL_CLAIM, OP_POOL_DEPOSIT, OP_POOL_OWED, OP_POOL_SPEND, OP_POOL_SYNC};

use crate::wallet::look::ink::{OFF, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, text, wrapped};
use crate::wallet::look::shapes::fill;
use crate::wallet::state::State;

/// Nothing is proved, signed or sent for this wallet now: the form may be
/// typed in.
pub fn idle(state: &State) -> bool {
    crate::wallet::screen::shield::pool_review::idle(state)
}

/// A call proved and held whose review is not on show: it can be reviewed
/// again on fresh readings.
pub fn stalled(state: &State) -> bool {
    crate::wallet::shield::pool_place::stalled(state)
}

/// What the job `op` does, over how long it has run.
fn doing(op: u16) -> &'static str {
    match op {
        OP_POOL_SPEND => "Making the proof on this computer",
        OP_POOL_SYNC => "Reading the pool",
        OP_POOL_OWED => "Asking the pool for refused payouts",
        OP_POOL_CLAIM => "Reading the payout to claim",
        OP_POOL_DEPOSIT => "Preparing the deposit",
        _ => "Working",
    }
}

/// The job under way from `y`, `w` wide, or the call on its way; the y under
/// it, or `y`.
pub fn proving(state: &State, fb: &mut PaintBuffer, x: u32, y: u32, w: u32) -> u32 {
    if state.shield_ui.waiting.is_none() {
        let Some((head, said)) = super::on_way::on_way(state) else { return y };
        plain(fb, x, y, Kind::Label, head);
        let y = y + line(Kind::Label) + px(8);
        return y + wrapped(fb, x, y, w, Kind::Body, &said, SOFT) + px(24);
    }
    let job = &state.shield_ui.job;
    let op = state.shield_ui.waiting.map_or(0, |w| w.op);
    plain(fb, x, y, Kind::Label, doing(op));
    let mut y = y + line(Kind::Label) + px(8);
    let said = match (&job.phase, job.permille) {
        (Some(p), Some(k)) => {
            format!("{p}, {}%. {} s so far. Nothing is signed or sent yet.", k / 10, job.elapsed_s)
        }
        _ => format!("{} s so far. Nothing is signed or sent yet.", job.elapsed_s),
    };
    text(fb, x, y, Kind::Body, &said, SOFT);
    y += line(Kind::Body) + px(10);
    if op != OP_POOL_SPEND {
        return y + px(14);
    }
    let bar = Rect::new(x, y, w, px(6));
    fill(fb, bar, OFF);
    if let Some(k) = job.permille {
        fill(fb, Rect::new(x, y, w * u32::from(k.min(1000)) / 1000, bar.h), TEXT);
    }
    y + bar.h + px(24)
}
