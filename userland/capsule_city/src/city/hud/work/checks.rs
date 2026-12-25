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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! The proof the code works: every test case run with its result, whether it
//! was a sealed test the user approved or one the tester added, and below
//! it the verdict of the reviewer in its own words.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::steps::by_role;
use nonos_city::world::work::Work;

use super::super::style::*;
use super::text::{fit, wrap};

pub fn paint(fb: &mut PaintBuffer, work: &Work, (x, y, w, h): (u32, u32, u32, u32)) {
    let review_h = px(200).min(h / 2);
    let tests_h = h.saturating_sub(review_h + px(10));
    tests(fb, work, (x, y, w, tests_h));
    review(fb, work, (x, y + tests_h + px(10), w, review_h));
}

fn card(fb: &mut PaintBuffer, (x, y, w, h): (u32, u32, u32, u32), name: &str) {
    fb.fill_round(x, y, w, h, px(12), hud_roles().surface);
    fb.stroke_round(x, y, w, h, px(12), px(1), hud_roles().rule);
    fb.text_ttf((x + pad()) as i32, (y + px(14)) as i32, name, ink(), body());
}

fn tests(fb: &mut PaintBuffer, work: &Work, (x, y, w, h): (u32, u32, u32, u32)) {
    card(fb, (x, y, w, h), "Tests");
    let passed = work.cases.iter().filter(|c| c.result == 1).count();
    let failed = work.cases.iter().filter(|c| c.result == 0).count();
    let sum = format!("{passed} passed, {failed} failed");
    let sw = fb.measure_ttf(&sum, small()).max(0) as u32;
    let tone = if failed > 0 {
        ember()
    } else if passed > 0 {
        ok_ink()
    } else {
        muted()
    };
    fb.text_ttf((x + w - pad() - sw) as i32, (y + px(18)) as i32, &sum, tone, small());
    if work.cases.is_empty() {
        let none = "No test has run yet";
        fb.text_ttf((x + pad()) as i32, (y + px(56)) as i32, none, muted(), small());
        return;
    }
    let row = px(54);
    let fits = (h.saturating_sub(px(56)) / row).max(1) as usize;
    let first = work.cases.len().saturating_sub(fits);
    for (i, c) in work.cases.iter().enumerate().skip(first) {
        let ry = y + px(52) + (i - first) as u32 * row;
        let (label, colour) = match c.result {
            1 => ("PASS", ok_ink()),
            0 => ("FAIL", ember()),
            _ => ("NOT RUN", muted()),
        };
        let pw = chip_filled(fb, x + pad(), ry, label, colour);
        let tx = (x + pad() + pw + px(10)) as i32;
        let room = (x + w).saturating_sub(pad()) as i32 - tx;
        let name = c.name.rsplit('/').next().unwrap_or(&c.name);
        fb.text_ttf(tx, ry as i32 + off(2), &fit(fb, name, room, small()), ink(), small());
        let kind =
            if c.sealed { "sealed test, approved by the user" } else { "added by the tester" };
        let what = format!("{kind}, {} ms", c.duration_ms);
        fb.text_ttf(tx, ry as i32 + off(22), &fit(fb, &what, room, small()), muted(), small());
    }
}

fn review(fb: &mut PaintBuffer, work: &Work, (x, y, w, h): (u32, u32, u32, u32)) {
    card(fb, (x, y, w, h), "Review");
    let reviewer = by_role(work, 3);
    let (label, colour, reason) = match reviewer.and_then(|r| r.review.as_ref()) {
        Some((0, why)) => ("APPROVED", ok_ink(), why.as_str()),
        Some((1, why)) => ("TURNED DOWN", ember(), why.as_str()),
        _ if reviewer.is_some_and(|r| r.speaking) => ("READING", accent(), ""),
        _ => ("WAITING", hud_roles().edge, "The reviewer reads the change once every test passes"),
    };
    let cw = fb.measure_ttf(label, small()).max(0) as u32 + px(20);
    chip_filled(fb, (x + w).saturating_sub(pad() + cw), y + px(12), label, colour);
    let room = w.saturating_sub(2 * pad()) as i32;
    let max = (h.saturating_sub(px(56)) / px(22)) as usize;
    for (i, l) in wrap(fb, reason, room, small(), max.max(1)).iter().enumerate() {
        let ly = y + px(52) + i as u32 * px(22);
        fb.text_ttf((x + pad()) as i32, ly as i32, l, ink(), small());
    }
}
