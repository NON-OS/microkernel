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

//! The lines the model writes for the header's notice.

/// The notice beside a one-time link the core just made.
pub const INVITATION: &str = "a one-time link for one person: show the code or copy the link";

pub const NO_ADDRESS: &str = "no address yet; type /address to make one";
pub const NOT_A_LINK: &str = "that is not a SimpleX link: it starts with https:// or simplex:/";

/// Above the oldest item kept, while the page before it is on its way.
pub const FETCHING_OLDER: &str = "fetching older messages";
/// Above the first item of a chat.
pub const CHAT_START: &str = "the start of this chat";
/// Under the view while newer items are below it.
pub const NEWER_BELOW: &str = "newer messages below: Page Down";

/// The button on a stopped core's pane.
pub const TRY_AGAIN: &str = "Try again  (Ctrl+R)";
/// The core's pane while every launch answers busy: init is installing it.
pub const SETTING_UP: &str = "SimpleX is being set up";
/// Why the core stopped when the launch itself was refused.
pub const NOT_SET_UP: &str = "SimpleX could not be set up; try again";

pub const NO_REQUEST: &str = "no one has asked to connect";

/// The keys of the window, under the chat list.
pub const KEYS: &str = "Ctrl+N invite  Ctrl+D address  Ctrl+L connect  Ctrl+A accept";

/// Where the profile about to be made is kept. Homes kept across reboots are
/// not in yet (docs/using/simplex.md), so every session today is live.
pub const HOME_LIVE: &str =
    "This session is live: when the computer powers off, the profile, contacts and messages go with it.";

pub const CONNECTING: &str = "connecting; the chat appears when they accept";
