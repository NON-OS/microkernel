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
//! The people on the catwalk: the keeper breathing of the hall on its square,
//! every agent in its own dress, running or at rest by its door, greyed
//! while the owner has it halted, a marker of its colour over its head,
//! and the owner, the shinobi of the terminal, among them.

use nonos_city::render::frame::mix;
use nonos_city::render::palette::agent;
use nonos_city::City;
use nonos_eventlog::Role;

use super::art::Art;
use super::canvas::{Canvas, Pen, PLAIN};
use super::dress::dress;
use super::people::{Figure, Owner};
use super::view::View;

/// Where the keeper stands, and how high over the feet a marker floats.
pub const KEEPER: i64 = 178;
pub const MARK: i64 = 58;

fn stand(c: &mut Canvas, img: &nonos_scene::npx::Image, x: i64, ground: i64, pen: Pen) {
    let fw = img.fw() as i64;
    c.draw(img, (x - fw / 2, ground - img.h as i64 + 1), pen, |_, _| true);
}

pub fn figures(
    c: &mut Canvas,
    art: &Art,
    city: &City,
    figs: &[Figure],
    owner: &Owner,
    now: u64,
    v: View,
) {
    let View { cam, ground } = v;
    let breath = Pen { frame: (now / 1500 % 2) as usize, flip: true, ..PLAIN };
    stand(c, &art.keeper, KEEPER - cam, ground, breath);
    for f in figs {
        let a = &city.agents[f.agent];
        let builder = a.role == Role::Builder;
        let moves = if builder { &art.builder } else { &art.worker };
        let beat = now / 90 + f.agent as u64 * 3;
        let (img, frame) = match f.running {
            true => (&moves.run, beat % 8),
            false => (&moves.idle, (now / 240 + f.agent as u64) % 4),
        };
        let colour = if a.halted { mix(agent(a.id), 0xFF60_6470, 200) } else { agent(a.id) };
        let clothes = dress(colour, a.id as u32, builder);
        let pen = Pen { frame: frame as usize, flip: f.west, dress: &clothes };
        stand(c, img, f.x - cam, ground, pen);
    }
    let (img, frame) = match owner.moving {
        true => (&art.owner.run, owner.x / 16 / 6 % 8),
        false => (&art.owner.idle, (now / 240 % 4) as i64),
    };
    let pen = Pen { frame: frame as usize, flip: owner.west, ..PLAIN };
    stand(c, img, owner.at() - cam, ground, pen);
}

/// Over every agent, a diamond of its colour bobbing in its own glow.
pub fn markers(c: &mut Canvas, city: &City, figs: &[Figure], now: u64, View { cam, ground }: View) {
    for f in figs {
        let a = &city.agents[f.agent];
        if a.halted {
            continue;
        }
        let bob = ((now / 160 + f.agent as u64) % 4) as i64;
        let bob = if bob == 3 { 1 } else { bob };
        let (x, y) = (f.x - cam, ground - MARK - bob);
        let colour = agent(a.id);
        c.glow((x, y), 7, colour, 110);
        for (dy, w) in [(-2i64, 0i64), (-1, 1), (0, 2), (1, 1), (2, 0)] {
            c.fill((x - w, y + dy), (2 * w + 1, 1), colour);
        }
        c.fill((x, y - 1), (1, 1), 0xFFFF_FFFF);
    }
}
