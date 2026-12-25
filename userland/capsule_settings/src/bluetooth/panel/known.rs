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

//! What Settings knows of driver.bt_usb0, as the service last answered.

use nonos_bt_proto::{Asked, Bond, Failed, Health, Level, Link, Name, BONDS_MAX, LEVELS_MAX};

use super::digits::Digits;
use super::reach::Reach;

#[derive(Default)]
pub struct Panel {
    /// The service's port, as the registry last named it.
    pub port: Option<u32>,
    pub reach: Reach,
    pub health: Option<Health>,
    pub link: Option<Link>,
    pub bonds: [Bond; BONDS_MAX],
    pub bond_count: usize,
    pub levels: [Level; LEVELS_MAX],
    pub level_count: usize,
    /// What pairing asks of the user now.
    pub asked: Asked,
    /// The digits typed so far, when pairing asks for the device's.
    pub digits: Digits,
    /// The highlighted device in the list.
    pub cursor: usize,
    /// What the last thing asked of the service did, for the page to say.
    pub notice: Option<&'static str>,
    /// When this window's PAIR was taken, on the uptime clock, so the page
    /// can count the window down. Another window's PAIR leaves it unset.
    pub window_from_ms: Option<i64>,
    /// The pairing window this page opened has closed since: shown until
    /// the next PAIR.
    pub window_closed: bool,
    /// When BONDS and BATTERY were last asked.
    pub listed_ms: Option<i64>,
    /// Why the last pairing failed, as FAILED says.
    pub failed: Option<Failed>,
    /// This window's pairing asked for a passkey (shown or typed), so a
    /// mismatch then was a wrong passkey. Cleared by the next PAIR.
    pub passkey_asked: bool,
    /// The controller row as last said on serial (`controller_news`).
    pub said_controller: Option<&'static str>,
    /// The pairing failure, and the closed window, last said on serial
    /// (`pairing_news`).
    pub said_failed: Option<Failed>,
    pub said_closed: bool,
    /// BONDS has been read once, so a bond it lists after can be new.
    pub bonds_read: bool,
    /// A device paired in this page's window: a bond came that was not
    /// listed before. Cleared by the next PAIR (`outcome.rs`).
    pub paired: bool,
    pub said_paired: bool,
    /// When pairing began waiting on the user or the device, so a wait
    /// with no answer can time out (`outcome.rs`).
    pub asked_from_ms: Option<i64>,
    pub said_stuck: bool,
    pub request_id: u32,
}

impl Panel {
    pub const fn new() -> Self {
        Self {
            port: None,
            reach: Reach::Unasked,
            health: None,
            link: None,
            bonds: [Bond {
                kind: 0,
                addr: [0; 6],
                authenticated: false,
                linked: false,
                name: Name::NONE,
            }; BONDS_MAX],
            bond_count: 0,
            levels: [Level { place: 0, instance: 0, percent: 0 }; LEVELS_MAX],
            level_count: 0,
            asked: Asked::None,
            digits: Digits::new(),
            cursor: 0,
            notice: None,
            window_from_ms: None,
            window_closed: false,
            listed_ms: None,
            failed: None,
            passkey_asked: false,
            said_controller: None,
            said_failed: None,
            said_closed: false,
            bonds_read: false,
            paired: false,
            said_paired: false,
            asked_from_ms: None,
            said_stuck: false,
            request_id: 0,
        }
    }

    pub fn has(&self, flag: u8) -> bool {
        self.link.is_some_and(|l| l.has(flag))
    }

    /// The Bluetooth switch went off: the radio is reset and the pairing it
    /// was in the middle of is over, so the question it asked, the digits
    /// typed for it and the wait on it go too. The next answer of the
    /// service says what holds once the radio is back.
    pub fn radio_went_off(&mut self) {
        self.asked = Asked::None;
        self.digits.clear();
        (self.asked_from_ms, self.said_stuck) = (None, false);
    }

    /// No Bluetooth to ask: no service running, or one that answers with no
    /// controller. The page looks again less and less often (absent.rs).
    pub fn nothing_there(&self) -> bool {
        match self.reach {
            Reach::NoService => true,
            Reach::Answered => {
                self.link.is_some_and(|l| l.state == nonos_bt_proto::ops::NO_CONTROLLER)
                    || self.health.is_some_and(|h| !h.controller)
            }
            Reach::Unasked | Reach::NoAnswer => false,
        }
    }
}
