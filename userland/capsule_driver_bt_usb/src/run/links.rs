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

//! Links one after another on a controller that is up (Vol 4, Part E, 7.8.4).

use nonos_bt_hci::host::{Connect, DEFAULT_LINK, DEFAULT_SCAN};
use nonos_bt_hci::{usb::UsbHci, HciError, Host};

use super::ended::ended;
use super::env::CapsuleEnv;
use super::power::IDLE_MS;
use super::say::say;
use crate::link::{begin, find_hid_with, look_scan, serve, Desk as _, End, Private};
use crate::nbtc::ops::{CONNECTING, IDLE, SCANNING, SECURING};
use crate::usb::XhciPipes;

/// Said when a low battery turns the looks to the low-duty scan, and back.
const SAVING: &[u8] =
    b"battery under 20%: looking for devices less often until pairing or the charger";
const NOT_SAVING: &[u8] = b"looking for devices as usual";

pub fn links(
    host: &mut Host<UsbHci<XhciPipes>>,
    mut us: Private,
    env: &mut CapsuleEnv,
) -> HciError {
    let mut was_off = false;
    let mut saving = false;
    loop {
        // Turned off: the run ends here, any link already hung up (`turns`);
        // the controller is reset and given back (`controller`, `drive`).
        if !env.desk.powered() {
            return HciError::Off;
        }
        let scan = env.desk.board().scan;
        if scan && was_off {
            us.resume(); // back on after off: next address drawn fresh (E-72)
        }
        was_off = !scan;
        let me = match us.refresh(host, env) {
            Ok(me) => me,
            Err(e) => return e,
        };
        env.desk.board().state = if scan { SCANNING } else { IDLE };
        if !scan {
            env.desk.wait_for(IDLE_MS, |b| b.scan);
            continue;
        }
        let scan = look_scan(nonos_libc::on_low_battery(), env.may_pair());
        let now_saving = scan != DEFAULT_SCAN;
        if now_saving != core::mem::replace(&mut saving, now_saving) {
            say(&[if now_saving { SAVING } else { NOT_SAVING }]);
        }
        let peer = match find_hid_with(host, env, &me, scan) {
            Ok(Some(peer)) => peer,
            Ok(None) => continue,
            Err(e) => return e,
        };
        env.desk.board().state = CONNECTING;
        env.desk.board().heard_name = peer.name;
        let (peer_type, peer, scan, link) = (peer.kind, peer.addr, DEFAULT_SCAN, DEFAULT_LINK);
        let c = Connect { scan, peer_type, peer, link };
        let link = match host.connect(&c) {
            Ok(link) => link,
            Err(HciError::Transport(e)) => return HciError::Transport(e),
            Err(_) => continue, // stopped advertising, or controller refused
        };
        say(&[b"connected"]);
        env.desk.board().state = SECURING;
        let end = begin(host, &link, &me, env).and_then(|s| match s {
            Some(mut s) => serve(host, &mut s, env),
            None => Ok(End::GaveUp("pairing could not start")),
        });
        if let Err(e) = ended(host, end, link.handle, &env.desk) {
            return e;
        }
    }
}
