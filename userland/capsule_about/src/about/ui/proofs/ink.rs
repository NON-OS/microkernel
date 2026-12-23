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

//! The colour a state is drawn in. Cyan is for what was proven in this boot
//! and for nothing else on these screens.

use nonos_toolkit::design::roles::{INK, PAPER};
use nonos_toolkit::theme::{roles, Opaque};

use crate::about::data::proofs::judge::state::State;

pub fn of(state: State) -> Opaque {
    match state {
        State::Proven => roles().accent,
        State::Failed => amber(),
        _ => roles().muted,
    }
}

/// The amber of the house on its own two grounds; another theme brings its
/// own warning colour, which reads on its ground.
fn amber() -> Opaque {
    let r = roles();
    match r.bg.argb() {
        bg if bg == INK.ground => Opaque::new(INK.warn),
        bg if bg == PAPER.ground => Opaque::new(PAPER.warn),
        _ => r.warn,
    }
}
