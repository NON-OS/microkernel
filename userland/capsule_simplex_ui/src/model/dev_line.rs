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

//! On a development image alone, the one-time link the core made, as one
//! serial line, so a test rig on another machine can connect to it, and a
//! fixed line for each step of a chat a two-machine walk waits on: the
//! core ready, the person's own server set, an address made, a contact joined, a message sent or
//! received, a file received whole, a message deleted by the contact, the
//! chats kept by the box and a save of them whole, the window asking for
//! the name of a core with no profile yet, and the window stopped on
//! setup's choice. A step's line names no one and carries no text. The
//! lines exist only in a build with the `invitation-line` feature, which
//! Capsule.mk names in CAPSULE_DEV_CARGO_FEATURES alone; a release build
//! has no such line and no text of it.

use alloc::string::String;

use super::focus::Focus;

/// The serial line for a one-time link the core made, in a development
/// build; None in every other.
#[cfg(feature = "invitation-line")]
pub fn invitation_line(link: &str) -> Option<String> {
    let link = crate::proto::clean::words(link);
    Some(alloc::format!("[SIMPLEX] invitation: {link}"))
}

/// The serial line for a one-time link the core made, in a development
/// build; None in every other.
#[cfg(not(feature = "invitation-line"))]
pub fn invitation_line(_link: &str) -> Option<String> {
    None
}

/// A step of a chat a walk on two machines waits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    CoreReady,
    ServerSet,
    AddressMade,
    Joined,
    Sent,
    Received,
    FileDone,
    DeletedByContact,
    Kept,
    Saved,
    NameAsked,
    NotAllowed,
}

/// The serial line for `step`, in a development build; None in every other.
#[cfg(feature = "invitation-line")]
pub fn step_line(step: Step) -> Option<String> {
    Some(String::from(match step {
        Step::CoreReady => "[SIMPLEX] core ready",
        Step::ServerSet => "[SIMPLEX] server set",
        Step::AddressMade => "[SIMPLEX] address made",
        Step::Joined => "[SIMPLEX] contact joined",
        Step::Sent => "[SIMPLEX] message sent",
        Step::Received => "[SIMPLEX] message received",
        Step::FileDone => "[SIMPLEX] file received",
        Step::DeletedByContact => "[SIMPLEX] message deleted by contact",
        Step::Kept => "[SIMPLEX] chats kept",
        Step::Saved => "[SIMPLEX] chats saved",
        Step::NameAsked => "[SIMPLEX] name asked",
        Step::NotAllowed => "[SIMPLEX] stopped: setup runs only NONOS software",
    }))
}

/// The serial line for `step`, in a development build; None in every other.
#[cfg(not(feature = "invitation-line"))]
pub fn step_line(_step: Step) -> Option<String> {
    None
}

impl super::state::Model {
    /// The line of `step`, for the pump to write, in a development build.
    pub(super) fn say_step(&mut self, step: Step) {
        self.serial.extend(step_line(step));
    }

    /// A core with no profile yet ended without listening: the name field
    /// takes the keys, the notice says why, and a development build says
    /// so on serial, the name itself never. True: the window must repaint.
    pub fn asked_name(&mut self) -> bool {
        self.focus = Focus::Name;
        self.notice = String::from(super::says::NO_PROFILE);
        self.say_step(Step::NameAsked);
        true
    }

    /// The window stopped for `why`: shown once, with the list in front of
    /// a name the start no longer asks for, and said in a development build
    /// when it is setup's choice. True when the window must repaint.
    pub fn stopped(&mut self, why: &'static str) -> bool {
        if self.notice == why {
            return false;
        }
        if matches!(self.focus, Focus::Name | Focus::Named) {
            self.focus = Focus::List;
        }
        self.notice = String::from(why);
        if why == super::says::NOT_ALLOWED {
            self.say_step(Step::NotAllowed);
        }
        true
    }
}
