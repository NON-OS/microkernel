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

//! The power-off confirmation's words, drawn as the shared `Dialog`
//! (render/prompts.rs) over the toasts, since a toast's words may come from
//! any app, and put in the trusted band while it is up, where no window
//! draws over it.

use super::prompt_buttons::POWER_OFF;
use super::prompts::Words;

const TITLE: &str = "Power off and wipe memory?";
const NOTE: &str = "Every window closes and memory is wiped before the machine turns off. \
Anything not kept is gone, a saved file too.";

pub(super) fn words() -> Words {
    Words { title: TITLE.into(), body: NOTE.into(), buttons: POWER_OFF, warn_cut: None }
}
