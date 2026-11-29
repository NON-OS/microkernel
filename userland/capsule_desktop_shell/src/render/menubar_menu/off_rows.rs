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

/*
 * The menu rows that open an app setup can turn off, as the dispatcher in
 * server/handlers/menubar_action.rs maps them. A row whose app is off is
 * drawn dim, and the dispatcher opens nothing for it.
 */

use super::action::MenuAction;
use crate::apps_off::is_off;

fn service(action: MenuAction) -> Option<&'static [u8]> {
    match action {
        MenuAction::OpenFiles => Some(b"app.file_manager"),
        MenuAction::Browser => Some(b"app.browser"),
        _ => None,
    }
}

/* Whether a row opens an app that is off. */
pub(super) fn off(action: MenuAction) -> bool {
    service(action).is_some_and(is_off)
}
