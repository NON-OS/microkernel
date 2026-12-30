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

/*
 * The Qwen step: which pinned tier the Terminal's qwen runs when no tier
 * is named, chosen among those that fit this machine's memory, by the
 * rule the store and the model fetcher hold a tier to. It starts on the
 * stick tier, Qwen3 0.6B, when that fits (qwen/default.rs).
 */

use crate::render;
use crate::render::chrome;
use crate::render::ink::Style;
use crate::render::theme::{HINT, REFUSED};
use crate::render::widgets::{lines, text::cat, text::size};
use crate::server::step::{default_key, list_nav, Outcome};
use crate::state::Context;

use super::{mode, qwen_rows};
use crate::qwen::For;

/*
 * Setup runs from the release stick, which carries one tier, Qwen3 0.6B,
 * under its live plan (tools/nonos_seal/media.py): the kernel imports it
 * with no network, held to its signed SHA-256 pin. Every other tier is
 * downloaded, from Hugging Face unless this build names a NONOS mirror
 * (mk/22-models.mk), and held to its pin the same way.
 */
const WHERE: &[u8] = b"Qwen3 0.6B is on this stick and installs offline. Any other tier is downloaded and checked against its signed SHA-256 pin. The installed N\xD8NOS keeps the model on its disk.";

/* An amnesic stick: the model is held in memory for this session. */
const SESSION: &[u8] = b"Qwen3 0.6B is on this stick and installs offline. Any other tier is downloaded and checked against its signed SHA-256 pin. Either is held in memory and gone at power off.";

/* No NONOS disk at all: nothing can hold a model. */
const NO_DISK: &[u8] = b"This start has no N\xD8NOS disk to hold a model, so none is offered: Enter goes on without one. Choose Install on the Mode step to have one on the disk it writes.";

/* The store has not settled: whether this boot has a disk is not known yet. */
const FINDING: &[u8] =
    b"Still finding this boot's N\xD8NOS disk. The tiers open here as soon as it has loaded.";

/* QEMU's software CPU: why a small tier is chosen. */
const TCG: &[u8] = b"QEMU's software CPU is slow: the smallest Qwen3 answers soonest.";

/* The most lines of hints under the list on any canvas. */
const AFTER_LINES: u32 = 8;

pub fn draw(ctx: &Context) {
    render::frame(ctx, b"Qwen model", b"Which model does qwen run in the Terminal?", chrome::LIST);
    let l = render::layout_of(ctx);
    let cv = &mut render::canvas(ctx);
    let install = mode::keeps(ctx);
    let who = ctx.qwen.who(install);
    let after = 2 * l.gap + AFTER_LINES * Style::Hint.step(&l);
    let room = (l.body_end - l.body_y).saturating_sub(after);
    let y = qwen_rows::draw(cv, &ctx.qwen, install, room) + l.gap;
    let y = match qwen_rows::hidden_line(&ctx.qwen, install) {
        Some(line) => lines::say(cv, y, line.as_bytes(), Style::Hint, HINT),
        None => y,
    };
    let (mut line, mut s) = ([0u8; 192], [0u8; 24]);
    let rule: &[u8] = match who {
        For::Installed => {
            b". A tier is listed when what it needs to run leaves 1 GiB for the system."
        }
        For::Session => {
            b". A tier is listed when its file and its run fit in memory less the larger of 1 GiB and a quarter."
        }
        For::NoDisk => b".",
    };
    let y = match ctx.qwen.memory {
        Some(m) => {
            let said = cat(&mut line, &[b"This computer has ", size(m, &mut s), rule]);
            lines::say(cv, y, said, Style::Hint, HINT)
        }
        None => {
            let said = b"The memory of this computer could not be read, so no model is offered; qwen tiers in the Terminal lists them later.";
            lines::say(cv, y, said, Style::Hint, REFUSED)
        }
    };
    let said = match who {
        For::Installed => WHERE,
        For::Session => SESSION,
        For::NoDisk if ctx.qwen.pending => FINDING,
        For::NoDisk => NO_DISK,
    };
    let y = lines::say(cv, y + l.pad, said, Style::Hint, HINT);
    if who == For::Installed && ctx.qwen.tcg {
        lines::say(cv, y, TCG, Style::Hint, HINT);
    }
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    let install = mode::keeps(ctx);
    let mut row = ctx.qwen.row(install);
    if let Some(o) = list_nav(&mut row, ctx.qwen.open(install) + 1, code) {
        ctx.qwen.picked = Some(row);
        return o;
    }
    default_key(code)
}
