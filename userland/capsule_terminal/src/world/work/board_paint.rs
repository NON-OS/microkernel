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

//! The board over the world: this tab's jobs down the page, each with its
//! id, its command line and how it stands in the colour of a running,
//! finished or failed job, and the keys at the foot.

use nonos_app_skeleton::PaintBuffer;

use super::job_line::standing;
use super::Board;
use crate::paint::metrics::Metrics;
use crate::world::text::{text, Ink};

const KEYS: &[u8] = b"up down pick   Enter go to it in the console   Esc step back";
const EMPTY: &[u8] = b"No jobs in this tab. End a long command with & to run it behind.";

impl Board {
    /// `foot`: the height the walkthrough's strip keeps at the bottom.
    pub fn paint(&self, fb: &mut PaintBuffer, font_scale: u32, foot: u32) {
        let m = Metrics::new(fb, font_scale);
        let cols = (fb.width / m.adv).saturating_sub(4).min(96);
        let room = fb.height.saturating_sub(foot);
        let lines = (room / m.lh).saturating_sub(2).min(20);
        if !self.open || cols < 40 || lines < 8 {
            return;
        }
        let (w, h) = (cols * m.adv, (lines + 1) * m.lh);
        let (x0, y0) = ((fb.width - w) / 2, room.saturating_sub(h) / 2);
        let ink = Ink::frame(fb, (x0, y0, w, h), 3 * m.lh);
        let at = |c: u32, r: u32| (x0 + (c + 2) * m.adv, y0 + r * m.lh + m.lh / 2);
        let right = x0 + w - 2 * m.adv;
        text(fb, &m, at(0, 0), b"THE JOBS BOARD", ink.cyan, right);
        text(fb, &m, at(0, 1), b"Every tab's jobs, as `jobs` lists them.", ink.dim, right);
        if self.rows.is_empty() {
            text(fb, &m, at(0, 3), EMPTY, ink.paper, right);
        }
        let shown = (lines - 5) as usize;
        let first = self.row.saturating_sub(shown - 1);
        for (i, job) in self.rows.iter().enumerate().skip(first).take(shown) {
            let (y, picked) = (3 + (i - first) as u32, i == self.row);
            if picked {
                fb.fill_rect(x0 + m.adv, at(0, y).1, w - 2 * m.adv, m.lh, ink.band);
            }
            // With jobs in more than one tab, each says its tab, from 1.
            let id = match self.rows.iter().any(|j| j.tab != job.tab) {
                true => alloc::format!("{} %{}", job.tab + 1, job.id),
                false => alloc::format!("%{}", job.id),
            };
            text(fb, &m, at(0, y), id.as_bytes(), if picked { ink.cyan } else { ink.dim }, right);
            let (tag, tone) = standing(job, &ink);
            let c = cols.saturating_sub(4 + tag.len() as u32);
            text(fb, &m, at(6, y), &job.cmd, ink.paper, at(c.saturating_sub(2), y).0);
            text(fb, &m, at(c, y), tag.as_bytes(), tone, right);
        }
        text(fb, &m, at(0, lines - 1), KEYS, ink.dim, right);
    }
}
