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
//
// Host-side harness for the command palette's matcher and query buffer.
//
// The panel and its rows are the toolkit's `Menu` now, placed and hit-tested in
// `paint/palette_view.rs`; that geometry is proven in `terminal_line_proofs`
// (palette_menu_tests.rs, palette_ptr_tests.rs, palette_wash_tests.rs).
// `index.rs` is left out on purpose: it borrows `State`, which drags in the
// whole capsule. Its fixed actions are mounted (`actions.rs`), and the room it
// keeps for every row is a compile-time assertion beside it.

#[path = "palette_host/actions.rs"]
mod actions;
#[path = "palette_host/filtering.rs"]
mod filtering;
#[path = "palette_host/mounts.rs"]
mod mounts;
#[path = "palette_host/state.rs"]
mod state;
#[path = "palette_host/support.rs"]
mod support;
#[path = "palette_host/verb_words.rs"]
mod verb_words;

use mounts::palette;
