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

use crate::settings::schema::rows::Tone;
use crate::settings::state::State;
use crate::wifi::{Lease, NetStatus};

use super::valbuf::ValBuf;

/// What a person is told when no address can ever come.
pub const NO_CARD: &str = "No network card NØNOS can start on this computer";
/// No link is up yet.
pub const WAITING_LINK: &str = "Waiting for a cable or a Wi-Fi network";
/// The link is up and DHCP is asking.
pub const WAITING_ADDRESS: &str = "Waiting for an address from the network";
/// The network service did not answer in time.
pub const NOT_ANSWERING: &str = "The network service is not answering";
/// No network service is running on this boot.
pub const NO_NETWORK: &str = "No network is running on this boot";
/// The link is up and DHCP got no answer.
pub const NO_LEASE: &str = "Connected, but the network gave no address";
/// The network gave an address, but nothing past it answers: no way out, or
/// a sign-in page answering for every site.
pub const NO_INTERNET: &str = "Connected, but no internet";
/// The network answers every site itself: it wants a sign-in first.
pub const SIGN_IN: &str = "Connected, but it wants you to sign in";
/// The line under it: where the sign-in is, and that nothing opens it.
pub const SIGN_IN_WHY: &str =
    "It asks on a page of its own, which NØNOS does not open. S says why.";

/// The line under it with no card: what can stand in for one.
pub const NO_CARD_WHY: &str =
    "A USB Ethernet adapter, or a phone sharing its connection over USB, can stand in for one.";

/// The line under the Connection row, when there is one to say.
pub fn link_note(state: &State) -> Option<&'static str> {
    match state.wifi_diag.net {
        NetStatus::NoCard => Some(NO_CARD_WHY),
        NetStatus::Bound { .. } if state.wifi_diag.no_internet && state.wifi_diag.sign_in => {
            Some(SIGN_IN_WHY)
        }
        _ => None,
    }
}

pub fn link_state(state: &State) -> (ValBuf, Tone) {
    let mut b = ValBuf::new();
    let tone = match state.wifi_diag.net {
        NetStatus::Bound { .. } if state.wifi_diag.no_internet && state.wifi_diag.sign_in => {
            b.push_str(SIGN_IN);
            Tone::Warn
        }
        NetStatus::Bound { .. } if state.wifi_diag.no_internet => {
            b.push_str(NO_INTERNET);
            Tone::Warn
        }
        NetStatus::Bound { .. } => {
            b.push_str("Connected");
            Tone::Ok
        }
        NetStatus::Unbound { port: 0 } => {
            b.push_str(WAITING_LINK);
            Tone::Idle
        }
        NetStatus::Unbound { .. } => {
            b.push_str(WAITING_ADDRESS);
            Tone::Idle
        }
        NetStatus::NoLease { .. } => {
            b.push_str(NO_LEASE);
            Tone::Warn
        }
        NetStatus::NoCard => {
            b.push_str(NO_CARD);
            Tone::Warn
        }
        NetStatus::NoReply => {
            b.push_str(NOT_ANSWERING);
            Tone::Warn
        }
        NetStatus::NoService => {
            b.push_str(NO_NETWORK);
            Tone::Idle
        }
    };
    (b, tone)
}

pub fn addr(b: &mut ValBuf, state: &State, pick: fn(&Lease) -> [u8; 4]) -> Tone {
    match &state.wifi_diag.net {
        NetStatus::Bound { lease, .. } => b.push_ipv4(pick(lease)),
        _ => b.push_str("--"),
    }
    Tone::Idle
}

pub fn adapter(b: &mut ValBuf, state: &State) -> Tone {
    if state.wifi_adapter_count == 0 {
        b.push_str("None detected");
        return Tone::Idle;
    }
    b.push_bytes(state.wifi_adapters[0].name());
    Tone::Idle
}
