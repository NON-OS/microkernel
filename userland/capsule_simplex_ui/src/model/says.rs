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

//! The lines the model writes for the header and its notice.

use super::focus::Conn;

/// The notice beside a one-time link the core just made.
pub const INVITATION: &str = "a one-time link for one person: show the code or copy the link";
/// While the core makes a link it asked its relay for: what it waits on,
/// and what to do when nothing comes.
pub const MAKING_LINK: &str = "making a one-time link: SimpleX asks its relay over the network \
     chosen in Settings, which can take a few minutes; if no link comes, check that network, then \
     press Ctrl+N again";
/// The same for the address, made once on its relay.
pub const MAKING_ADDRESS: &str = "making your address: SimpleX asks its relay over the network \
     chosen in Settings, which can take a few minutes; if none comes, check that network, then \
     press Ctrl+D again";

/// The core could not read a link that looked like one.
pub const BAD_LINK: &str = "SimpleX could not read that link: ask them to send it again, then \
     paste all of it here with Ctrl+L and Ctrl+V";
/// The relay no longer gives the link out: its one use is spent, or whoever
/// made it took it back.
pub const USED_LINK: &str = "that link was used already or taken back: ask them for a new one, \
     then paste it here with Ctrl+L and Ctrl+V";
/// The link leads to someone the person has.
pub const HAVE_THEM: &str = "nothing new to connect: that link is of someone in your chats, or of \
     someone you are connecting to already";
/// The link leads to a group the core did not join.
pub const GROUP_SHUT: &str = "that group was not joined: you are in it or joining it already, or \
     it needs a newer SimpleX";
/// A name the core would not take on its first start.
pub const NAME_RULE: &str = "SimpleX takes a name of letters, digits and single spaces, at most \
     50 characters, with none of # @ , . / ' \" `: type another and press Enter";

pub const NO_ADDRESS: &str = "no address yet; type /address to make one";
pub const NOT_A_LINK: &str =
    "that is not a SimpleX link: paste the whole link they gave you, which starts with https:// or simplex:/";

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
/// What the install waits for, and how long it may take.
pub const SETTING_UP_NOTE: &str = "Its chat program is installed from the install medium, or from \
     the Marketplace over Tor when the medium does not carry it. This takes a few minutes, up to \
     about fifteen on a slow machine; the window goes on by itself.";
/// The core's pane once the install has gone on past screen.rs INSTALL_MS.
pub const SETTING_UP_LONG: &str = "SimpleX is still not set up";
/// What is known then: only the time, since a failed install is tried
/// again and answers as one still going.
pub const SETTING_UP_LONG_NOTE: &str =
    "Its chat program has not been installed in twenty minutes. \
     It is tried again by itself; the Marketplace says why under SimpleX.";
/// On the name card once the name is given: the first start with it makes
/// the databases, waited for up to start_phase.rs WAIT_MS.
pub const STARTING_NAMED: &str =
    "starting SimpleX with this name; a first start can take up to ten minutes";
/// The core's pane while its first start runs.
pub const STARTING: &str = "Starting SimpleX";
/// What the first start waits for, and how long it may take: its runs are
/// waited for up to start_phase.rs WAIT_MS, ten minutes.
pub const STARTING_NOTE: &str = "A first start makes its databases, which can take up to ten \
     minutes on a slow machine; a later start takes moments. The window goes on by itself.";
/// Why the core stopped when the launch itself was refused.
pub const NOT_SET_UP: &str = "SimpleX could not be set up. Press Ctrl+R to try again; if it \
     fails again, the Marketplace says why under SimpleX.";
/// The core is software installed here, which setup's choice does not run,
/// on a start that keeps nothing: setup asks again at the next start.
pub const NOT_ALLOWED: &str =
    "SimpleX is software installed on this computer, and setup chose to run only NONOS \
     software. Setup asks again at the next start: power off, start again, and at Installed \
     software choose \"Also software installed here\". SimpleX then starts by itself.";
/// The same on a computer that keeps setup's answers: setup asks again only
/// when Settings asks it to, and the answer is given in setup.
pub const NOT_ALLOWED_KEPT: &str =
    "SimpleX is software installed on this computer, and setup chose to run only NONOS \
     software. To choose again, open Settings, then Security, and press \"Ask about installed \
     software at the next start\". Start again, and at Installed software choose \"Also \
     software installed here\". SimpleX then starts by itself.";

/// The notice while the core has no profile and its name is asked for.
/// The core ended before it listened while the box keeps the chats, so it
/// had a profile: ended for another reason, said as seen.
pub const KEPT_ENDED: &str =
    "SimpleX ended before it answered; this computer keeps its chats, so no new name is asked";
pub const NO_PROFILE: &str = "SimpleX has no profile on this computer yet";

pub const NO_REQUEST: &str = "no one has asked to connect";

/// The keys of the window, under the chat list.
/// What the header says while the window has no channel to the chat
/// program, and while that channel is asked for the chats.
pub const LINK_DOWN: &str = "not connected";
pub const LINK_WAITING: &str = "connecting";

/// The header's words once the core is up and the channel, or the chat list
/// on it, has not come for LINK_LONG_MS: only how long, and that the window
/// still waits, since nothing more is known.
pub const LINK_DOWN_LONG: &str = "no answer for a minute; still waiting";
pub const LINK_WAITING_LONG: &str = "no chat list for a minute; still waiting";
/// How long the hello and the chat list are waited for before it is said.
pub const LINK_LONG_MS: i64 = 60_000;

/// The header's word for how far the window is: none once it is ready.
pub fn link_words(conn: Conn) -> &'static str {
    match conn {
        Conn::Offline => LINK_DOWN,
        Conn::Waiting => LINK_WAITING,
        Conn::Ready => "",
    }
}

/// What the right pane says above the ways to begin (model/begin.rs) when
/// no chat is open: there is none yet, or one is to be chosen.
pub const NO_CHATS: &str = "No chats yet. Begin one with someone:";
pub const CHOOSE_CHAT: &str = "Choose a chat, or begin a new one:";

/// The words of the right pane with no chat open.
pub fn nothing_open(model: &super::state::Model) -> &'static str {
    if model.chats.is_empty() {
        NO_CHATS
    } else {
        CHOOSE_CHAT
    }
}

/// The keys of the actions, each with its word, for the foot of the list.
pub const KEYS: [&str; 4] = ["Ctrl+N invite", "Ctrl+D address", "Ctrl+L connect", "Ctrl+A accept"];

/// Where the profile about to be made is kept: live until the person types
/// `/keep` (model/keep.rs).
pub const HOME_LIVE: &str = "This session is live: when the computer powers off, the profile, \
     contacts and messages go with it. To keep them on this computer, type /keep once you are in.";

/// `/keep` that the box could not do: a boot that keeps nothing has no disk
/// to keep them on.
pub const NOT_KEPT: &str = "the chats could not be kept on this computer: a boot that keeps \
     nothing (amnesic, or from the stick) cannot keep them; on an installed system, type /keep again";

/// Said as the link is given to the core, before it answers: what comes
/// next, over the network route setup chose, Tor or Nym.
pub const CONNECTING: &str = "the link goes to SimpleX, which connects over the network route; \
     this can take a few minutes; the chat appears once their app is online, and for an address \
     once they accept";

/// In place of a call: the phone side has a call button, and this window
/// takes no call.
pub const NO_CALLS: &str = "they tried to call: calls do not work in this window, so write instead";

/// The core could not write: the computer has no room left.
pub const NO_ROOM: &str = "SimpleX could not save, most likely because this computer has no \
     room left: delete files or chats you do not need, then try again";

/// Whether the core's error names, `words`, say it had no room to write:
/// a name that ends in "full" (SQLite's FULL, a store full) or speaks of no
/// space.
pub fn no_room(words: &str) -> bool {
    words.split_whitespace().any(|w| {
        let w = w.to_ascii_lowercase();
        w.ends_with("full") || w.contains("nospace") || w == "enospc"
    })
}

/// Anything else the core refused, `words` its own names for it.
pub fn refused(words: &str) -> alloc::string::String {
    alloc::format!("SimpleX could not do that ({words}): try again in a moment, and close and open SimpleX if it keeps failing")
}
