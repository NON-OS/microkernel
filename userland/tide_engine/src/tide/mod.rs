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
//! The tide: a model too large to keep is read through memory once per
//! wave, a unit at a time, each unit applied to every row of the wave while
//! the next is read. Memory holds two units, the rows and their caches.

mod ahead;
mod ahead_reader;
mod ahead_shared;
mod buf;
mod buf_pick;
mod cache;
mod fitted;
mod fitted_file;
mod head;
mod held;
mod hooks;
mod moe_layer;
mod parts;
mod parts_prefetch;
mod plan;
mod prefetch;
mod reads;
mod recent;
mod recent_ahead;
mod recent_keep;
mod wave;
mod window;

pub use ahead::{ahead, Ahead};
pub use ahead_reader::Reader;
pub use buf::{SpanBuf, Spans};
pub use cache::{ExpertCache, ReadOrKept};
pub use fitted::{Fitted, Profile};
pub use fitted_file::FittedError;
pub use held::Held;
pub use hooks::{Chain, Hooks};
pub use parts::{HeadError, PartRead, Parts};
pub use plan::{Plan, Unit, UnitKind};
pub use prefetch::{IoError, Prefetch};
pub use reads::Tide;
pub use recent::Recent;
pub use wave::wave;
