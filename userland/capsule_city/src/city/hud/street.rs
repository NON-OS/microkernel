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
//! Street: the keys to walk by, the agent picked with the file it is
//! working on, and what the hand of the user can do where they stand: halt or
//! resume the agent within reach, approve or refuse a sealed suite on the
//! the plaza of hall.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::City;

use super::state::Hud;
use super::style::*;

pub fn paint(fb: &mut PaintBuffer, city: &City, hud: &Hud) {
    let r = super::layout::street(fb.width, hud.replaying.is_some(), reaches(city, hud));
    paint_at(fb, city, hud, r);
}

/// Whether the hand of the user reaches something, so the caption is taller.
pub fn reaches(city: &City, hud: &Hud) -> bool {
    hand(city, hud).is_some()
}

/// The caption in the rectangle `r`.
pub fn paint_at(fb: &mut PaintBuffer, city: &City, hud: &Hud, (x, y, w, h): super::layout::Rect) {
    let picked = hud.picked;
    let hand = hand(city, hud);
    glass(fb, x, y, w, h);
    let keys = "Left and Right walk  ·  Tab next agent  ·  E map";
    fb.text_ttf((x + pad()) as i32, (y + pad()) as i32, keys, muted(), small());
    let line = match city.agents.get(picked) {
        Some(a) => {
            let file = a.building.and_then(|b| city.buildings.get(b)).map(|b| b.path.as_str());
            match (a.halted, file) {
                (true, _) => format!("Agent {} is halted by the owner", a.id),
                (false, Some(path)) => format!("Agent {} is writing {}", a.id, path),
                (false, None) => format!("Agent {} is waiting by the hall", a.id),
            }
        }
        None => format!("{} agents in the city", city.agents.len()),
    };
    fb.text_ttf((x + pad()) as i32, (y + pad() + px(22)) as i32, &line, ink(), body());
    if let Some(hand) = hand {
        fb.text_ttf((x + pad()) as i32, (y + pad() + px(46)) as i32, &hand, warm(), small());
    }
}

/// What the hand of the user can do where they stand, if anything.
fn hand(city: &City, hud: &Hud) -> Option<String> {
    if hud.at_hall {
        if let Some(suite) = city.hall.pending.values().next() {
            return Some(format!("Y approve  ·  N refuse  the sealed suite {suite}"));
        }
    }
    let a = city.agents.get(hud.picked).filter(|_| hud.near)?;
    Some(match a.halted {
        true if a.task.is_some() => format!("H  set agent {} back to its task", a.id),
        true => return None,
        false => format!("H  halt agent {}", a.id),
    })
}
