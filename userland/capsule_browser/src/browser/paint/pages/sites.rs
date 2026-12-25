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
use nonos_toolkit::design::size::CONTROL_H;
use nonos_toolkit::widgets::{Controls, Row};

use crate::browser::paint::pages::cells::{px, site_tile, TILE};
use crate::browser::paint::pages::rows::{self, place};
use crate::browser::shell::host_shown::host_shown;
use crate::browser::shell::site_data::{words, NONE_KEPT};
use crate::browser::shell::Shell;
use crate::browser::ui::list_geom::ListGeom;
use crate::browser::ui::page_key::key;
use crate::browser::ui::page_part::PagePart;

/// The Site data list, by site name: each row names the site as the
/// address bar would (shell/host_shown.rs), says in plain words what it
/// keeps, and has a button that forgets all of it.
pub fn paint(shell: &Shell, g: &ListGeom, fb: &mut PaintBuffer, c: &mut Controls<PagePart>) {
    if shell.sites.is_empty() {
        return rows::empty(fb, g, NONE_KEPT);
    }
    rows::frame(fb, g, shell.sites.len());
    for (i, k) in shell.sites.iter().enumerate() {
        let r = g.row_rect(i);
        if !rows::shown(fb, g, r) {
            continue;
        }
        let (name, said) = (host_shown(&k.site).0, words(k));
        let row = Row::new(&name).note(&said);
        let row = row.leading(px(TILE) as u32).trailing(px(CONTROL_H) as u32);
        let forget = PagePart::Remove(i, key(&k.site, 0));
        let (lead, _) = place(fb, g, c, (r, row), (None, Some(forget)));
        site_tile(fb, lead, &name);
    }
}
