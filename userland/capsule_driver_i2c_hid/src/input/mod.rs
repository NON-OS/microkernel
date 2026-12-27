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

pub mod drop_run;
mod dropped;
pub mod gesture;
mod lights;
mod poll;
mod post;
mod publish;
mod publish_screen;
mod publish_touch;
mod release;
pub mod sample;

/// How the lines about dropped input begin.
const SAYS: &str = "[i2chid]";

pub use drop_run::DropRun;
pub use gesture::TouchGesture;
pub(crate) use lights::sync_light;
pub use poll::poll;
pub use release::{key_tick, pad_tick, release_held, release_touch_click, screen_tick};
