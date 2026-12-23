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

//! The receipt: what was written, what was read back, and the identifiers
//! a firmware boot menu will show for this disk, after an update the ones
//! it already had. Then the one instruction that matters: take the stick
//! out before restarting.

use nonos_app_skeleton::PaintBuffer;

use crate::install::format::{bytes, hex_prefix};
use crate::install::state::State;
use crate::install::tpm_owner::Owned;
use crate::install::ui::frame::Body;
use crate::install::ui::widgets::{card, kv};
use crate::install::ui::{text, theme};

/// Lines in the receipt card.
pub const RECEIPT_LINES: u32 = 8;

pub fn paint(state: &State, fb: &mut PaintBuffer, b: Body) {
    if state.removing() {
        return super::done_removed::paint(state, fb, b);
    }
    let Some(o) = state.outcome.as_ref() else { return };
    let m = &b.m;
    let said = if state.updating() {
        "NØNOS is updated, its data volume is as it was, and every sector read back."
    } else {
        "NØNOS is on the disk, and every sector read back as written."
    };
    text::line(fb, b.x, b.y, said, theme::OK, m.body_px);

    let card_y = b.y + m.line_h + m.gap;
    let inner = card(fb, m, b.x, card_y, b.w, m.card_h(RECEIPT_LINES), "receipt");
    let (x, w) = (b.x + m.inset, b.w - 2 * m.inset);
    let mut r = kv(fb, m, x, inner, w, "written", &bytes(o.bytes_written), false);
    r = kv(fb, m, x, r, w, "read back", &bytes(o.bytes_verified), false);
    r = kv(fb, m, x, r, w, "write time", &alloc::format!("{} s", o.seconds), false);
    r = kv(fb, m, x, r, w, "store", &alloc::format!("{} files", o.store_files), false);
    r = kv(fb, m, x, r, w, "toolchains", o.toolchains.as_deref().unwrap_or("-"), false);
    r = kv(fb, m, x, r, w, "kernel measurement", &hex_prefix(&state.boot.kernel_blake3), true);
    let disk = core::str::from_utf8(&o.disk_guid).unwrap_or("");
    let part = core::str::from_utf8(&o.partition_guid).unwrap_or("");
    r = kv(fb, m, x, r, w, "disk", disk, true);
    kv(fb, m, x, r, w, "boot partition", part, true);

    let y = card_y + m.card_h(RECEIPT_LINES) + m.gap;
    text::line(
        fb,
        b.x,
        y,
        "Remove the USB stick, then press Enter to restart.",
        theme::FOREGROUND,
        m.body_px,
    );
    // A refused restart says so here (event/after.rs), never silently.
    let (said, tone) = match state.notice.as_deref() {
        Some(why) => (why, theme::WARN),
        None => ("The computer boots NØNOS from its own disk from now on.", theme::MUTED),
    };
    text::line(fb, b.x, y + m.line_h, said, tone, m.body_px);
    if let Some(owned) = state.owned {
        let (said, tone) = owned_text(owned);
        text::line(fb, b.x, y + 2 * m.line_h, &said, tone, m.body_px);
    }
}

/// What became of the TPM ownership question.
fn owned_text(owned: Owned) -> (alloc::string::String, u32) {
    match owned {
        Owned::Sealed => ("NØNOS owns this computer's TPM.".into(), theme::OK),
        Owned::Declined => ("The TPM was left as it was.".into(), theme::MUTED),
        Owned::Stopped { errno, done } => (
            alloc::format!("The TPM was not taken over ({errno}, steps done {done:#x})."),
            theme::WARN,
        ),
    }
}
