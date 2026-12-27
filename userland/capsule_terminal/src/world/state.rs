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

//! The state of the world: whether it is in front, its scene and the parts
//! drawn over it. Its fields are the world module.

use alloc::vec::Vec;

use nonos_scene::drive::Drive;
use nonos_scene::{Cell, Inputs, Renderer};
use nonos_toolkit::design::city_theme::CityTheme;

pub struct World {
    /// The world is in front; the tabs of the shell are behind it.
    pub on: bool,
    pub(super) scene: Option<Renderer>,
    pub(super) drive: Drive,
    pub(super) inputs: Inputs,
    /// When the counters were last read and the last frame shaded, in ms.
    pub(super) sampled_ms: i64,
    pub(super) shaded_ms: i64,
    pub(super) cells: Vec<Cell>,
    pub(super) lit: usize,
    pub(super) held: super::taps::Held,
    pub(super) timing: super::timing::Timing,
    pub(super) door: Option<super::door::Door>,
    pub(super) panel: super::panel::Panel,
    pub(super) guide: super::guide::Guide,
    pub(super) book: super::book::Book,
    pub(super) shop: super::shop::Shop,
    pub(super) rooms: super::rooms::Rooms,
    pub(super) work: super::work::Work,
    pub dmg: super::damage::Damage,
    /// The theme the street is graded in (design::city_theme), or None for
    /// the colours of the street.
    pub grade: Option<&'static CityTheme>,
    /// The Terminal window is in front of the desktop (rest_rule.rs).
    pub(super) focused: bool,
}
