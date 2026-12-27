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

use nonos_toolkit::widgets::Pointer;

use super::data::admission::{under, Admission};
use super::data::own;
use super::data::proofs::judge::step::Item;
use super::section::{Section, SECTIONS};
use super::ui::hit::Target;
use super::ui::proofs::sizes::{pane, Sizes};
use super::ui::proofs::{extent, lines};
use super::view::Proofs;

// The frame records the active pane extent and pixel scroll position.
pub struct State {
    pub section: Section,
    pub scroll: u32,
    pub fb_w: u32,
    pub fb_h: u32,
    pub view_h: u32,
    pub content_h: u32,
    /// What this boot proved. Sampled once the first frame is up (`sample`)
    /// and once a second while it is on show, so painting it never waits on
    /// IPC or the TPM.
    pub proofs: Proofs,
    // Process grants and admission are sampled after the first frame, and the
    // boot posture, one small read each, at open.
    pub held: Option<u64>,
    pub admission: Admission,
    pub dma_warning: Option<&'static [u8]>,
    pub disk_warning: Option<&'static [u8]>,
    /// The pointer over the window, and what is under it.
    pub pointer: Pointer,
    pub hover: Option<Target>,
}

impl State {
    pub fn new() -> Self {
        State {
            section: Section::Proofs,
            scroll: 0,
            fb_w: 0,
            fb_h: 0,
            view_h: 0,
            content_h: 0,
            proofs: Proofs::new(),
            held: None,
            admission: Admission::Unread,
            dma_warning: own::dma_warning(),
            disk_warning: own::disk_warning(),
            pointer: Pointer::new(),
            hover: None,
        }
    }
    /// What the first frame is not drawn with, read once it is up: what this
    /// boot proved, which reads the process table and the registry, asks the
    /// attestation service and hashes, and the grants and admission of this
    /// window. Until then the board says it is reading this boot.
    pub fn sample(&mut self) {
        self.proofs.refresh();
        self.held = own::held_mask();
        self.admission = own::admission();
    }

    pub fn record_extent(&mut self, view_h: u32, content_h: u32) {
        self.view_h = view_h;
        self.content_h = content_h;
        self.scroll = self.scroll.min(self.max_scroll());
    }
    /// How this window was admitted, on the word of the kernel of this boot:
    /// one that is not proven proves nothing about a program.
    pub fn admission_now(&self) -> Admission {
        let kernel = self.proofs.board.as_ref().and_then(|b| b.step(Item::Kernel));
        under(self.admission, kernel.is_some_and(|k| k.proven()))
    }
    pub fn max_scroll(&self) -> u32 {
        self.content_h.saturating_sub(self.view_h)
    }
    pub fn select(&mut self, section: Section) -> bool {
        if self.section == section {
            return false;
        }
        self.section = section;
        self.scroll = 0;
        if section == Section::Proofs {
            self.proofs.refresh();
        }
        true
    }
    /// Take a fresh sample while the proofs are on screen, and ask the TPM
    /// when that is due. True when the window should repaint.
    pub fn refresh_proofs(&mut self) -> bool {
        if self.section != Section::Proofs {
            return false;
        }
        self.proofs.tick();
        true
    }
    /// How far the open Proofs screen can scroll.
    pub fn proofs_max_scroll(&self) -> u32 {
        let sizes = Sizes::of(self.fb_w, self.fb_h);
        let pane = pane(self.fb_w, self.fb_h, &sizes);
        let (content, view) = extent(&self.proofs, &pane, &sizes);
        content.saturating_sub(view)
    }
    /// Scroll so that the chosen line shows whole.
    pub fn reveal_line(&mut self) {
        let sizes = Sizes::of(self.fb_w, self.fb_h);
        let pane = pane(self.fb_w, self.fb_h, &sizes);
        self.proofs.scroll = lines::reveal(&self.proofs, &pane, &sizes);
    }
    pub fn select_next_section(&mut self) {
        let next = (self.section.index() + 1) % SECTIONS.len();
        self.select(SECTIONS[next]);
    }
    pub fn select_prev_section(&mut self) {
        let prev = (self.section.index() + SECTIONS.len() - 1) % SECTIONS.len();
        self.select(SECTIONS[prev]);
    }
}
