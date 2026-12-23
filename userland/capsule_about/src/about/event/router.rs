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

use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind};

use super::{keys, proofs, scroll};
use crate::about::section::Section;
use crate::about::state::State;
use crate::about::ui::hit::{self, Target};
use crate::about::ui::hover::{on_pointer, rehover};

pub fn on_event(state: &mut State, event: InputEvent) -> EventOutcome {
    if let Some(out) = on_pointer(state, &event) {
        return out;
    }
    match event.kind {
        InputKind::ButtonDown => pressed(state, event.x, event.y),
        InputKind::Wheel => scroll::wheel(state, event.delta_y),
        _ if event.is_key_down() => keys::on_key(state, event.code, event.flags),
        _ => EventOutcome::Idle,
    }
}

// The router owns no geometry: it asks the functions the frame was painted
// with, so a press can only act on what was drawn under it. A line is chosen
// by the first press and opened by the same one, as a tile is.
fn pressed(state: &mut State, x: i32, y: i32) -> EventOutcome {
    state.pointer.pressed(x, y);
    let out = match hit::at(state, x, y) {
        Some(Target::Nav(section)) if state.select(section) => EventOutcome::Repaint,
        Some(Target::Nav(Section::Proofs)) if state.proofs.back() => EventOutcome::Repaint,
        Some(Target::Line(at)) => {
            state.proofs.choose(at);
            state.proofs.open();
            EventOutcome::Repaint
        }
        Some(Target::Key(key)) => proofs::act(state, key),
        _ => EventOutcome::Idle,
    };
    match rehover(state) && out == EventOutcome::Idle {
        true => EventOutcome::Repaint,
        false => out,
    }
}
