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

//! Every step, and the states of each that put the most on its screen.

use nonos_wifi_client::{SavedError, SAVED_UNREADABLE};
use setup_screen_proofs::keep::INSTALL;
use setup_screen_proofs::keyless::quiet::QUIET_MS;
use setup_screen_proofs::keyless::{Found, Keyless};
use setup_screen_proofs::render::screens::unsaved;
use setup_screen_proofs::server::order::*;
use setup_screen_proofs::state::Context;

use crate::filled::{answer, answered, heard, keys, refused, tiers};

pub struct Case {
    pub name: &'static str,
    pub step: u8,
    pub set: fn(&mut Context),
}

const fn case(name: &'static str, step: u8, set: fn(&mut Context)) -> Case {
    Case { name, step, set }
}

pub const CASES: [Case; 40] = [
    case("01-keyboard", KEYBOARD, |c| c.kbd_sel = 1),
    case("01-keyboard-late", KEYBOARD, |c| c.store_late = true),
    case("01-keyboard-late-keyless", KEYBOARD, |c| {
        c.store_late = true;
        c.keyless = Keyless::default();
        let found = || Found { built_in: false, usb: true, dma_off: true, ..Found::default() };
        assert!(c.keyless.tick(QUIET_MS, found));
    }),
    case("02-time-zone", TIME_ZONE, |c| c.tz_off = 1),
    case("02-time-zone-last", TIME_ZONE, |c| c.tz_off = 14),
    case("03-name", NAME, |c| keys(c, "satoshi")),
    case("03-name-empty", NAME, |_| {}),
    case("03-name-refused", NAME, |c| keys(c, "satoshi!")),
    case("04-computer", HOST, |c| keys(c, "workbench")),
    case("04-computer-long", HOST, |c| {
        keys(c, "workstation-lab-02-second-floor-east-wing-near-the-print-room-x");
        keys(c, "y");
    }),
    case("05-lock", LOCK, |_| {}),
    case("05-lock-refused", LOCK, |c| keys(c, "short\r")),
    case("05-lock-again", LOCK, |c| keys(c, "river and stone\r")),
    case("05-lock-chosen", LOCK, |c| keys(c, "river and stone\rriver and stone\r")),
    case("06-mode-install-boot", MODE, |c| c.install_boot = true),
    case("06-mode", MODE, |_| {}),
    case("06-mode-unavailable", MODE, |c| c.mode_sel = 1),
    case("06-mode-install", MODE, |c| c.mode_sel = 2),
    case("07-network", NETWORK, heard),
    case("07-network-passphrase", NETWORK, |c| {
        heard(c);
        c.mode_confirmed = INSTALL;
        c.net.sel = 6;
        (c.net.typing, c.net.pass_len) = (true, c.net.pass.len());
    }),
    case("07-network-refused", NETWORK, |c| {
        heard(c);
        c.mode_confirmed = INSTALL;
        c.net.sel = 2;
        c.net.result = Some(-13);
        c.net.tried = c.net.nets[1];
    }),
    case("07-network-refused-longest", NETWORK, |c| {
        answer(c, SAVED_UNREADABLE);
        c.net.cannot_keep = Some(SavedError::BootChanged);
    }),
    case("07-network-joined", NETWORK, |c| {
        answer(c, 0);
        c.net.joined = Some(c.net.nets[5]);
    }),
    case("08-route", ROUTE, |_| {}),
    case("08-route-tor", ROUTE, |c| c.route_sel = 1),
    case("09-privacy", PRIVACY, |_| {}),
    case("10-appearance", APPEARANCE, |_| {}),
    case("10-appearance-dropped", APPEARANCE, |c| {
        c.wall_sel = 11;
        c.walls_kept &= !(1 << 11 | 1 << 13 | 1 << 2);
    }),
    case("11-qwen", QWEN, |c| {
        tiers(c, 21);
        (c.qwen.picked, c.qwen.tcg) = (Some(4), true);
    }),
    case("11-qwen-small", QWEN, |c| {
        tiers(c, 3);
        c.qwen.memory = Some(2 << 30);
    }),
    case("11-qwen-no-disk", QWEN, |_| {}),
    case("12-apps", APPS, |c| {
        (c.apps_present, c.apps_off, c.apps_sel) = (0xFF, 0b0100_0010, 7);
    }),
    case("13-software", LOCAL_SOFTWARE, |_| {}),
    case("13-software-again", LOCAL_SOFTWARE, |c| {
        c.asking_again = Some(0);
        c.local_sel = 1;
    }),
    case("13-software-keeping", LOCAL_SOFTWARE, |c| {
        c.asking_again = Some(0);
        c.local_sel = 1;
        c.keeping = Some(setup_screen_proofs::keep::sure::Sure::new(
            b"/nonos/consent/local.token",
            &[7; 32],
            0,
        ));
    }),
    case("14-review", REVIEW, answered),
    case("14-review-install", REVIEW, |c| {
        answered(c);
        c.mode_confirmed = INSTALL;
        (c.net.remember, c.net.pass_len) = (true, 12);
    }),
    case("14-review-not-remembered", REVIEW, |c| {
        answered(c);
        c.mode_confirmed = INSTALL;
        refused(c, unsaved::KEYBOARD | unsaved::QWEN);
        c.net.unkept = Some(SavedError::BootChanged);
    }),
    case("14-review-refused", REVIEW, |c| {
        answered(c);
        refused(c, unsaved::KEYBOARD | unsaved::QWEN);
    }),
    case("14-review-all-refused", REVIEW, |c| {
        answered(c);
        refused(c, unsaved::ALL & !unsaved::COMPUTER);
    }),
];
