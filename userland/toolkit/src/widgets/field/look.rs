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

//! The colours and edge a field draws with, by state.

use super::Field;
use crate::design::scale::scale;
use crate::paint::mixer::over;
use crate::theme::contrast::{at_least, LARGE};
use crate::theme::{roles, Opaque, Translucent};

/// A field's body fill, hover wash, edge colour and width, ink and icon ink.
pub(super) struct Look {
    pub(super) fill: Opaque,
    pub(super) wash: Option<Translucent>,
    pub(super) edge: Opaque,
    pub(super) edge_w: u32,
    pub(super) ink: Opaque,
    pub(super) icon: Opaque,
}

impl Field<'_> {
    /// A `raised` body with a hairline `border_strong` edge. Focused swaps
    /// the edge for `accent` at two hairlines, which is the focus mark, and
    /// leaves the rest as it was; hovered adds `hover_wash`. Where the accent
    /// would not hold 3:1 against the washed body, the mark is in `text`. Text inks in `text`, the
    /// placeholder in `quiet` and the icon in `muted`. Disabled draws edge, ink and icon
    /// in `disabled` and ignores the other states.
    pub(super) fn look(&self) -> Look {
        let (r, hair, st) = (roles(), scale().hair(), self.state);
        let ink = if self.text.is_empty() { r.quiet } else { r.text };
        let icon = if st.disabled { r.disabled } else { r.muted };
        let look = |wash, edge, edge_w, ink| Look { fill: r.raised, wash, edge, edge_w, ink, icon };
        if st.disabled {
            return look(None, r.disabled, hair, r.disabled);
        }
        let wash = st.hovered.then_some(r.hover_wash);
        if st.focused {
            let under = wash.map_or(r.raised.argb(), |w| over(r.raised.argb(), w.argb()));
            let shows = at_least(r.accent.argb(), under, LARGE + 1);
            let mark = if shows { r.accent } else { r.text };
            return look(wash, mark, hair.saturating_mul(2), ink);
        }
        look(wash, r.border_strong, hair, ink)
    }
}
