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

//! The status line keeps what is wrong when it is too long for its strip:
//! whole when it fits, its first clause when only that fits, cut with an
//! ellipsis when not even that does.

use nonos_toolkit::widgets::text;
use settings_screen_proofs::settings::ui::status_bar::fitted;

const SAYS: &str = "Policy service unavailable - values shown are not stored";
const PX: f32 = 16.0;

#[test]
fn a_long_status_keeps_what_is_wrong() {
    let whole = text::width(SAYS, PX);
    assert_eq!(fitted(SAYS, whole, PX), SAYS);
    let head = text::width("Policy service unavailable", PX);
    assert_eq!(fitted(SAYS, head, PX), "Policy service unavailable");
    let cut = fitted(SAYS, head / 2, PX);
    assert!(cut.ends_with('\u{2026}') && text::width(&cut, PX) <= head / 2, "{cut}");
}
