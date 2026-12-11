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

use alloc::vec::Vec;

use super::Art;
use crate::npx::Image;

macro_rules! baked {
    ($bad:ident, $n:literal) => {
        Image::read(include_bytes!(concat!("../../art/city/original/", $n, ".npx"))).unwrap_or_else(
            |_| {
                $bad.push($n);
                Image::default()
            },
        )
    };
}

impl Art {
    pub fn load() -> Art {
        let mut b = Vec::new();
        let mut art = Art {
            sky: [baked!(b, "sky-1"), baked!(b, "sky-2"), baked!(b, "sky-3")],
            towers: baked!(b, "towers"),
            rooms: baked!(b, "towers-rooms"),
            walk: baked!(b, "catwalk"),
            strut: baked!(b, "strut"),
            boxes: [
                baked!(b, "control-box-1"),
                baked!(b, "control-box-2"),
                baked!(b, "control-box-3"),
            ],
            antenna: baked!(b, "antenna"),
            hotel: baked!(b, "hotel-sign"),
            monitor: baked!(b, "monitor"),
            neon: baked!(b, "neon"),
            scroll: baked!(b, "scroll"),
            lamp: baked!(b, "lamp"),
            market: baked!(b, "market"),
            board: baked!(b, "board"),
            busy: baked!(b, "busy"),
            vendor: baked!(b, "vendor"),
            idle: baked!(b, "hero-idle"),
            run: baked!(b, "hero-run"),
            broken: Vec::new(),
        };
        art.broken = b;
        art
    }
}
