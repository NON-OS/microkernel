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

//! The words the page's rows read, from what the service last said.

use nonos_bt_proto::ops::{CONNECTING, IDLE, NO_CONTROLLER, READY, SCANNING, SECURING};
use nonos_bt_proto::{Failed, Link, VERSION};

use crate::settings::schema::rows::Tone;

use super::act::NO_CONTROLLER_FOUND;
use super::known::Panel;
use super::notice::unreached;
use super::reach::Reach;

/// The controller: whether driver.bt_usb0 found one and brought it up, a
/// laptop's built-in one (on its internal USB) or a plugged-in adapter.
pub fn controller(p: &Panel) -> (&'static str, Tone) {
    match (p.reach, p.health) {
        (Reach::Unasked, _) => ("--", Tone::Idle),
        (Reach::Answered, Some(h)) if h.version != VERSION => {
            ("Bluetooth and Settings are different versions", Tone::Warn)
        }
        (Reach::Answered, Some(h)) if h.controller => ("Controller ready", Tone::Ok),
        (Reach::Answered, _) => (NO_CONTROLLER_FOUND, Tone::Warn),
        (reach, _) => (unreached(reach), Tone::Warn),
    }
}

/// The controller row when it reads otherwise than when it was last said on
/// serial, taken as said: so a boot check sees what this machine lacks once
/// the page has looked, and the log gets one line a change, not one a poll.
/// Nothing is said before the page has asked ("--").
pub fn controller_news(p: &mut Panel) -> Option<&'static str> {
    let (text, _) = controller(p);
    if text == "--" || p.said_controller == Some(text) {
        return None;
    }
    p.said_controller = Some(text);
    Some(text)
}

/// Said on serial when the window has closed with nothing paired.
pub const WINDOW_CLOSED_SAID: &str = "the pairing window closed";

/// A pairing that failed, or a window that ran out, said once on serial as
/// the page shows it: a prefix and the words. Said again only after it
/// clears (the next PAIR), so the log gets one line a pairing, not a poll.
pub fn pairing_news(p: &mut Panel) -> Option<(&'static str, &'static str)> {
    if p.reach != Reach::Answered {
        return None;
    }
    if p.failed.is_none() {
        p.said_failed = None;
    }
    if !p.window_closed {
        p.said_closed = false;
    }
    if let Some(f) = p.failed.filter(|f| p.said_failed != Some(*f)) {
        p.said_failed = Some(f);
        return Some(failed_line(f, p.passkey_asked));
    }
    if p.window_closed && !p.said_closed && !p.paired {
        p.said_closed = true;
        return Some(("", WINDOW_CLOSED_SAID));
    }
    None
}

/// Said while scanning is off: the service then holds no link and looks for
/// nothing, so Bluetooth is off until S (or P, to pair) turns it on.
pub const BT_OFF: &str = "Off; S turns it on";

/// The link, as LINK's state and flags give it.
pub fn status(p: &Panel) -> (&'static str, Tone) {
    let Some(l) = p.link.filter(|_| p.reach == Reach::Answered) else { return controller(p) };
    let device = (l.has(Link::KEYBOARD), l.has(Link::MOUSE));
    match l.state {
        NO_CONTROLLER => (NO_CONTROLLER_FOUND, Tone::Warn),
        // A link the device ended keeps scanning on, idle for a while
        // before it looks again; S then would turn Bluetooth off.
        IDLE if l.has(Link::SCANNING) => ("Waiting to look again", Tone::Idle),
        IDLE => (BT_OFF, Tone::Idle),
        SCANNING => ("Looking for devices", Tone::Idle),
        CONNECTING => ("Connecting", Tone::Idle),
        SECURING => ("Securing the link", Tone::Idle),
        READY => match device {
            (true, true) => ("Keyboard and mouse connected", Tone::Ok),
            (true, false) => ("Keyboard connected", Tone::Ok),
            (false, true) => ("Mouse connected", Tone::Ok),
            (false, false) => ("Connected", Tone::Ok),
        },
        _ => ("--", Tone::Idle),
    }
}

pub fn scanning(p: &Panel) -> (&'static str, Tone) {
    match p.link {
        Some(l) if p.reach == Reach::Answered && l.has(Link::SCANNING) => ("On", Tone::Ok),
        Some(_) if p.reach == Reach::Answered => ("Off", Tone::Idle),
        _ => ("--", Tone::Idle),
    }
}

/// Why a pairing failed, in words a person can act on, by the Pairing
/// Failed reason (Vol 3, Part H, 3.5.5). A reason with nothing to act on
/// reads as the pairing having stopped. Short enough that the whole line
/// fits the value at the usual text size.
pub fn failed_words(reason: u8) -> &'static str {
    match reason {
        0x01 => "no passkey was typed",
        0x02 | 0x03 => "it asks for other security",
        0x04 => "the digits did not match",
        0x05 => "the device would not pair",
        0x06 => "its key is too short",
        0x09 => "too many tries; wait",
        0x0b => "the keys did not match",
        0x0c => "the numbers did not match",
        _ => "the pairing stopped",
    }
}

/// The whole failure line, as the row and serial say it: who stopped it and
/// why. A mismatch after a passkey was shown or typed was a wrong passkey;
/// a link lost before pairing finished is said by the controller's reason
/// for the link going down (Vol 1, Part F, 2).
pub fn failed_line(f: Failed, passkey_asked: bool) -> (&'static str, &'static str) {
    if f.lost {
        return lost_line(f.reason);
    }
    match f.reason {
        // The device checked the digits and they were not its own: a
        // passkey typed or read wrong, not a device refusing.
        0x04 if passkey_asked => (FAILED_BY, WRONG_PASSKEY),
        r => (failed_by(f.by_peer), failed_words(r)),
    }
}

/// Said when a passkey shown or typed did not match.
pub const WRONG_PASSKEY: &str = "the passkey was wrong";

/// A link lost mid-pairing. Connection Timeout (0x08), LL Response Timeout
/// (0x22) and Connection Failed to be Established (0x3e) all mean the
/// device stopped answering: gone out of range, or switched off.
pub fn lost_line(reason: u8) -> (&'static str, &'static str) {
    match reason {
        0x08 | 0x22 | 0x3e => (LOST_BY, OUT_OF_RANGE),
        0x13 => (REFUSED_BY, "it stopped pairing"),
        _ => (LOST_BY, "the link dropped"),
    }
}

/// Said when the device stopped answering mid-pairing.
pub const OUT_OF_RANGE: &str = "out of range or switched off";

/// The start of a lost-link line.
pub const LOST_BY: &str = "Lost: ";

/// The start of the line when the device stopped it.
pub const REFUSED_BY: &str = "Refused: ";

/// The start of the line: who stopped it.
pub fn failed_by(by_peer: bool) -> &'static str {
    if by_peer {
        REFUSED_BY
    } else {
        FAILED_BY
    }
}

/// The start of the line when this side stopped it, or the digits were
/// wrong.
pub const FAILED_BY: &str = "Failed: ";
