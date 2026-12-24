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

//! The page a network that wants a sign-in is explained on, opened only
//! when the person presses S on the Network page: what such a network
//! asks, why this version does not open its page, and what can be done.
//! It opens nothing and sends nothing; it is drawn as the toolkit's dialog
//! over the window and said in the same words to a screen reader.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::{Dialog, Kind, Rect};

use crate::settings::state::State;
use crate::settings::ui::spoken::say_all;

/// The page's title.
pub const TITLE: &str = "This network wants a sign-in";
/// What the page says.
pub const BODY: &str = "Cafés and hotels often hold back the internet until you accept \
their terms on a page of their own. NØNOS goes out only through Tor or Nym, which cannot \
reach that page, so this version does not open it.";
/// Its one button, which closes it, as Escape, Enter and Space do.
pub const BUTTONS: [(&str, Kind); 1] = [("Close", Kind::Primary)];
/// Lines enough for the page to be read whole.
const LINES: u32 = 10;

/// The page as the toolkit draws it.
pub fn dialog() -> Dialog<'static> {
    Dialog::new(TITLE).body(BODY).body_lines(LINES).buttons(&BUTTONS).focus(0)
}

/// Whether the page can be asked for: a bound network that wants a
/// sign-in, on the Network page.
pub fn can_open(state: &State) -> bool {
    use crate::settings::section::Section;
    use crate::wifi::NetStatus;
    let bound = matches!(state.wifi_diag.net, NetStatus::Bound { .. });
    state.section == Section::Network
        && bound
        && state.wifi_diag.no_internet
        && state.wifi_diag.sign_in
}

/// Open the page, and say it.
pub fn open(state: &mut State) {
    state.wifi_diag.sign_in_open = true;
    say_all(&[alloc::string::String::from(TITLE), alloc::string::String::from(BODY)]);
}

/// Draw the page over the whole window when it is open.
pub fn paint(fb: &mut PaintBuffer, state: &State) {
    if state.wifi_diag.sign_in_open {
        dialog().draw(fb, Rect { x: 0, y: 0, w: state.win_w, h: state.win_h });
    }
}
