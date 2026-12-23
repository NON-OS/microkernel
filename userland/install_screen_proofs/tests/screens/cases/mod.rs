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

//! Every screen, and the states of each that put the most on it.

mod chosen;
mod start;
mod stopped;
mod written;

pub use chosen::{confirm, update};
use install_screen_proofs::install::state::State;
use install_screen_proofs::install::{full, ui};
pub use start::no_image;
pub use written::writing;

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::layout::{layout, window_layout, Layout};

use crate::shot::Shot;

pub struct Case {
    pub name: &'static str,
    /// Amber stands on the screen: something is lost, refused or broken.
    pub amber: bool,
    pub make: fn() -> State,
}

const fn case(name: &'static str, amber: bool, make: fn() -> State) -> Case {
    Case { name, amber, make }
}

pub fn cases() -> impl Iterator<Item = &'static Case> {
    start::START.iter().chain(chosen::CHOSEN).chain(written::WRITTEN).chain(stopped::STOPPED)
}

/// `s` as the whole screen, on `art` when there is one.
pub fn full_frame(s: &State, w: u32, h: u32, art: Option<&[u32]>) -> Shot {
    painted(s, layout(w, h), art, true)
}

/// `s` in a window of the desktop.
pub fn window_frame(s: &State, w: u32, h: u32) -> Shot {
    painted(s, window_layout(w, h), None, false)
}

fn painted(s: &State, l: Layout, art: Option<&[u32]>, active: bool) -> Shot {
    full::set(active, active);
    let (w, h) = (l.width, l.height);
    let mut px = vec![0; (w * h) as usize];
    ui::paint_full(s, &mut Canvas::new(&mut px, w as usize, l), art);
    Shot { w, h, px }
}
