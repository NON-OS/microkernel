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
//! The art the street is drawn with, all baked into the binary: the
//! the dusk of terminal, catwalk, struts, lamps and shinobi from nonos_scene,
//! the hall keeper from there too, and the towers of the City, workers and
//! builders, drawn in code by `art/draw.py` and `art/people.py`. Art that
//! does not decode is left blank and named.

use alloc::vec::Vec;
use nonos_scene::npx::Image;

macro_rules! baked {
    ($bad:ident, $path:literal, $n:literal) => {
        Image::read(include_bytes!(concat!($path, $n, ".npx"))).unwrap_or_else(|_| {
            $bad.push($n);
            Image::default()
        })
    };
}

macro_rules! scene {
    ($bad:ident, $n:literal) => {
        baked!($bad, "../../nonos_scene/art/city/baked/", $n)
    };
}

macro_rules! own {
    ($bad:ident, $n:literal) => {
        baked!($bad, "../art/baked/", $n)
    };
}

/// The two cycles of a figure.
pub struct Moves {
    pub run: Image,
    pub idle: Image,
}

pub struct Art {
    pub sky: [Image; 3],
    pub walk: Image,
    pub strut: Image,
    pub lamp: Image,
    pub board: Image,
    pub antenna: Image,
    pub towers: [Image; 7],
    pub owner: Moves,
    pub worker: Moves,
    pub builder: Moves,
    pub keeper: Image,
    /// The names of art that did not decode.
    pub broken: Vec<&'static str>,
}

impl Art {
    pub fn load() -> Art {
        let mut b = Vec::new();
        let mut art = Art {
            sky: [scene!(b, "sky-1"), scene!(b, "sky-2"), scene!(b, "sky-3")],
            walk: scene!(b, "catwalk"),
            strut: scene!(b, "strut"),
            lamp: scene!(b, "lamp"),
            board: scene!(b, "board"),
            antenna: scene!(b, "antenna"),
            towers: [
                own!(b, "tower-0"),
                own!(b, "tower-1"),
                own!(b, "tower-2"),
                own!(b, "tower-3"),
                own!(b, "tower-4"),
                own!(b, "tower-5"),
                own!(b, "tower-6"),
            ],
            owner: Moves { run: scene!(b, "hero-run"), idle: scene!(b, "hero-idle") },
            worker: Moves { run: own!(b, "worker-run"), idle: own!(b, "worker-idle") },
            builder: Moves { run: own!(b, "builder-run"), idle: own!(b, "builder-idle") },
            keeper: scene!(b, "vendor"),
            broken: Vec::new(),
        };
        art.broken = b;
        art
    }
}
