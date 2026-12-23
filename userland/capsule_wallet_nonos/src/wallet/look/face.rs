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

//! The faces of the design: Geist in three weights and JetBrains Mono, all
//! under the SIL Open Font Licence (assets/fonts/*-OFL.txt).

use nonos_toolkit::ttf::FontRef;
use spin::Once;

const GEIST: &[u8] = include_bytes!("../../../../assets/fonts/Geist-Regular.ttf");
const MEDIUM: &[u8] = include_bytes!("../../../../assets/fonts/Geist-Medium.ttf");
const SEMI: &[u8] = include_bytes!("../../../../assets/fonts/Geist-SemiBold.ttf");
const MONO: &[u8] = include_bytes!("../../../../assets/fonts/JetBrainsMono-Regular.ttf");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Sans,
    Medium,
    Semi,
    Mono,
}

static FACES: [Once<Option<FontRef<'static>>>; 4] =
    [Once::new(), Once::new(), Once::new(), Once::new()];

pub fn font(face: Face) -> Option<&'static FontRef<'static>> {
    let (slot, bytes) = match face {
        Face::Sans => (0, GEIST),
        Face::Medium => (1, MEDIUM),
        Face::Semi => (2, SEMI),
        Face::Mono => (3, MONO),
    };
    FACES[slot].call_once(|| FontRef::try_from_slice(bytes).ok()).as_ref()
}
