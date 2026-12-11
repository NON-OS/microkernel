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
//! The districts' architecture (art bible, sections 4 and 7): every
//! district builds in one of these styles, chosen by its name, so a crate
//! reads as a place of its own. A style is its wall and roof materials,
//! the shape of its windows and how its faces are divided.

use super::palette::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub wall: u32,
    pub roof: u32,
    /// A window width and height in pixels, and the pitch they repeat at
    /// across a face; a window of the width of the pitch is a ribbon.
    pub window: (i64, i64),
    pub pitch: i64,
    /// Pixels between vertical ribs, or 0 for none.
    pub ribs: i64,
    /// Whether the face is glass between mullions rather than a wall.
    pub curtain: bool,
    /// Whether each floor carries a ledge, as balconies.
    pub ledges: bool,
}

pub const STYLES: [Style; 4] = [
    // Arcology: stained concrete, tall windows, ribs between them.
    Style {
        wall: STEEL,
        roof: SLATE,
        window: (2, 3),
        pitch: 4,
        ribs: 8,
        curtain: false,
        ledges: false,
    },
    // Foundry: metal panels and ribbon windows a floor apart.
    Style {
        wall: mix(STEEL, MIST, 60),
        roof: STEEL,
        window: (9, 2),
        pitch: 10,
        ribs: 0,
        curtain: false,
        ledges: false,
    },
    // Spire: a curtain of dark glass on thin mullions.
    Style {
        wall: DUSK,
        roof: SLATE,
        window: (2, 4),
        pitch: 3,
        ribs: 0,
        curtain: true,
        ledges: false,
    },
    // Hive: small windows packed close over balcony ledges.
    Style {
        wall: mix(SLATE, STEEL, 128),
        roof: SLATE,
        window: (1, 2),
        pitch: 2,
        ribs: 0,
        curtain: false,
        ledges: true,
    },
];
