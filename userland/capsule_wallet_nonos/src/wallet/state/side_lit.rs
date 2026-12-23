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

//! Which place of the left column a screen lights.

use super::shield_ui_consts::*;
use super::side::Place;
use super::views::{
    VIEW_ACTIVITY, VIEW_BACKUP, VIEW_HOME, VIEW_RECEIVE, VIEW_REMOVE, VIEW_RESTORE, VIEW_SEND,
    VIEW_SETTINGS, VIEW_SHIELD,
};

/// The place `view` lights in the column, None for a screen no place
/// holds. A proof or a review lights the place it came `from`: an insert
/// is Notes', a payment Send's; the pool's forms are Notes'.
pub fn lit(view: u8, shield: u8, from: u8) -> Option<Place> {
    match (view, shield) {
        (VIEW_HOME, _) => Some(Place::Home),
        (VIEW_RECEIVE, _) => Some(Place::Receive),
        (VIEW_SEND, _) => Some(Place::Send),
        (VIEW_SHIELD, SHIELD_REVIEW) if from == SHIELD_HOME => Some(Place::Notes),
        (VIEW_SHIELD, SHIELD_SEND | SHIELD_REVIEW | SHIELD_PROVING) => Some(Place::Send),
        (VIEW_SHIELD, SHIELD_HOME | SHIELD_DEPOSIT | SHIELD_WITHDRAW) => Some(Place::Notes),
        (VIEW_SETTINGS | VIEW_BACKUP | VIEW_RESTORE | VIEW_REMOVE, _) => Some(Place::Settings),
        (VIEW_ACTIVITY, _) => Some(Place::Activity),
        _ => None,
    }
}
