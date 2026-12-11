// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{layout::Rect, EventOutcome, InputEvent, PaintBuffer, KEY_DOWN};

#[derive(Default)]
pub struct World {
    pub on: bool,
}
impl World {
    pub fn key(&self, _: &InputEvent) -> Option<EventOutcome> {
        None
    }
    pub fn paint(&mut self, _: &mut PaintBuffer, _: usize) -> bool {
        unreachable!()
    }
    pub fn tick(&mut self, _: i64) -> bool {
        unreachable!()
    }
    pub fn take_damage(&mut self) -> Option<Rect> {
        unreachable!()
    }
}

#[derive(Default)]
pub struct Palette {
    pub open: bool,
    pub text: Vec<u8>,
    pub selected: usize,
}

#[derive(Default)]
pub struct Terminal {
    pub world: World,
    pub palette: Palette,
    pub shell: Vec<u8>,
    pub key_at: i64,
    pub partial: bool,
    pub whole_owed: bool,
    pub active: usize,
    pub tabs: Vec<()>,
    pub line_only: bool,
    pub uptime_only: bool,
    pub row_painted: bool,
    pub font_scale: usize,
}

impl Terminal {
    pub fn frame_key(&self) -> bool {
        self.palette.open
    }
    pub fn on_event_inner(&mut self, event: InputEvent) -> EventOutcome {
        if !self.palette.open {
            self.shell.push(event.code as u8);
        } else if event.code == KEY_DOWN {
            self.palette.selected += 1;
        } else {
            self.palette.text.push(event.code as u8);
        }
        EventOutcome::Repaint
    }
    pub fn take_damage_inner(&mut self) -> Option<Rect> {
        core::mem::take(&mut self.line_only).then_some(Rect)
    }
    pub fn world_handoff(&mut self) {
        unreachable!()
    }
    pub fn hang_up_all(&mut self) {
        unreachable!()
    }
    pub fn paint_inner(&mut self, _: &mut PaintBuffer) {}
    pub fn on_tick_inner(&mut self) -> bool {
        false
    }
    pub fn world_feed(&mut self) -> bool {
        unreachable!()
    }
}
