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
//! Traffic: hover cars down both lanes of every street, their headlights
//! throwing light on the wet asphalt ahead, and on the high lanes over
//! every other block, flyers trailing light. Ambient life, on real roads.

use nonos_city::render::building::scramble;

use super::chunks::Key;
use super::gbuf::{kind, Gbuf, Texel};
use super::iso::View;
use super::lanes::{lanes, place, Lane};
use super::palette::*;
use super::prism::{block, Block, Face};

/// Cars in each lane, their speed, the flyers' height and speed.
const CARS: u32 = 3;
const SPEED: i64 = 40;
const HIGH: i64 = 64;
const FLY: i64 = 90;

fn car(g: &mut Gbuf, view: &View, l: &Lane, d: i64, z: i64, body: u32) {
    let (u, v) = l.at(d);
    let (lu, lv) = if l.along_u { (6, 3) } else { (3, 6) };
    let b =
        Block { u0: u - lu / 2, v0: v - lv / 2, u1: u + lu / 2, v1: v + lv / 2, z0: z, z1: z + 3 };
    let ahead = if l.back { -1 } else { 1 };
    block(g, view, b, &mut |f, a, up| match f {
        Face::Top => Texel { albedo: mix(body, INK, 110), emit: 0 },
        _ if up == 1 && (a == 0 || a == lu.max(lv) - 1) => {
            Texel { albedo: INK, emit: ramp(LAMP).hot }
        }
        _ => Texel { albedo: body, emit: 0 },
    });
    for k in 2..12 {
        let p = l.at(d + ahead * k);
        let at = view.at(p.0, p.1, if z > 10 { z } else { 0 });
        let i = at.1 * g.w as i64 + at.0;
        if at.0 >= 0 && at.1 >= 0 && (at.0 as usize) < g.w && (at.1 as usize) < g.h {
            let ground = matches!(g.kind[i as usize], kind::STREET | kind::WALK);
            if ground || z > 10 {
                g.shine(at, scale(LAMP, (12 - k as u32) * 20));
            }
        }
    }
}

/// Every car and flyer on the blocks in sight.
pub fn traffic(g: &mut Gbuf, view: &View, blocks: &[Key], now: u64) {
    for &b in blocks {
        let seed = scramble(b.0 as u32, b.1 as u32, 61);
        for (n, l) in lanes(b, 3).iter().enumerate() {
            for k in 0..CARS {
                let body = [SLATE, STEEL, mix(STEEL, MAGENTA, 40), mix(STEEL, CYAN, 40)]
                    [(scramble(seed, k, n as u32) % 4) as usize];
                car(g, view, l, place(l, k, seed ^ n as u32, SPEED, now), 2, body);
            }
            if (b.0 + b.1).rem_euclid(2) == 0 && n < 2 {
                car(
                    g,
                    view,
                    l,
                    place(l, 9, seed ^ 7 ^ n as u32, FLY, now),
                    HIGH + n as i64 * 12,
                    STEEL,
                );
            }
        }
    }
}
