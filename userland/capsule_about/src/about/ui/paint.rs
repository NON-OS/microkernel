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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;

use crate::about::sheet as sheets;
use crate::about::state::State;

use super::proofs::{self, sizes::Sizes};
use super::{sheet, sidebar, status_bar};

// The single frame funnel: ground, rail, the open section, then the foot.
// The surface dimensions land in the state on the way through, because this is
// the only place the pane and the height of the section are both known, and
// the scroll clamp needs the pair.
pub fn paint(state: &mut State, fb: &mut PaintBuffer) {
    fb.clear(roles().bg.argb());
    let (w, h) = (fb.width, fb.height);
    state.fb_w = w;
    state.fb_h = h;
    let sizes = Sizes::of(w, h);
    let pane = proofs::sizes::pane(w, h, &sizes);
    sidebar::paint(fb, state);
    match sheets::open(state) {
        Some(open) => {
            state.record_extent(pane.h, sheet::height(&open, &pane, &sizes));
            sheet::paint(fb, &open, &pane, state.scroll, &sizes);
            proofs::bar::beside(
                fb,
                &pane,
                sheet::height(&open, &pane, &sizes),
                state.scroll,
                &sizes,
            );
        }
        None => {
            state.record_extent(0, 0);
            state.proofs.scroll = state.proofs.scroll.min(state.proofs_max_scroll());
            proofs::paint(fb, &state.proofs, &pane, &sizes);
        }
    }
    status_bar::paint(fb, state);
}
