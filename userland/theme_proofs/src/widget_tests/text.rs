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

//! Text, wrapped and mono, and the scrolled views and scrollbars
//! that carry it.

use super::*;

mod scrollbar_hit;
mod scrollbar_read;
mod scrolled;
mod scrolled_cut;
mod text_clip;
mod text_clip_tail;
mod text_fit_size;
mod text_measure;
mod text_mono;
mod text_tail;
mod text_truncate;
mod text_wrap;
mod text_wrap_hard;
