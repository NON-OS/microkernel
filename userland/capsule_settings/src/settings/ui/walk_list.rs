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

//! The rows that are lists, a row an entry: how many each has now, and the
//! item each entry walks as. The walker, the heights and the hit test all
//! read this, so the length of a list is counted in one place.

use nonos_policy_proto::wallpaper_labels::WALLPAPER_LABELS;

use crate::settings::schema::rows::Row;
use crate::settings::state::State;
use crate::wifi::station::rows;

use super::metrics::metrics;
use super::net_lines;
use super::walk::Item;
use super::walk_metrics::{bt_rows, network_rows, saved_rows, sent_rows};

/// How many entries a list has, the item the walker gives each one, and
/// the height of each entry.
pub type List = (usize, fn(usize) -> Item, u32);

pub fn list_of(state: &State, r: &Row) -> Option<List> {
    let row = metrics().row_h;
    match r {
        Row::Networks => Some((network_rows(state), Item::Network, net_lines::row_h(state))),
        Row::Saved => Some((saved_rows(state), Item::Saved, row)),
        Row::Wallpapers => Some((WALLPAPER_LABELS.len(), |i| Item::Wallpaper(i as u8), row)),
        Row::AppRoutes => {
            Some((nonos_policy_proto::apps::OPTIONAL.len(), |i| Item::AppRoute(i as u8), row))
        }
        Row::BtDevices => Some((bt_rows(state), Item::BtDevice, row)),
        Row::Station => Some(station_list(state)),
        Row::Sent => Some((sent_rows(state), Item::Sent, metrics().row_note_h)),
        Row::Field(_) | Row::Live(..) | Row::Access(_) | Row::Action(..) => None,
    }
}

/// The address row as a list: one entry when the driver said where the
/// address came from, none when it did not, taller when a note goes with it.
fn station_list(state: &State) -> List {
    let (n, noted) = rows(state.wifi_diag.station);
    let m = metrics();
    (n, |_| Item::Station, if noted { m.row_note_h } else { m.row_h })
}
