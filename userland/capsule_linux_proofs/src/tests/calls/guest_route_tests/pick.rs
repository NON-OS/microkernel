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

//! What each network choice gives the stream of a guest.

use crate::route_choice::choice;
use nonos_policy_proto::route::{DIRECT, NYM, TOR};

use super::table::{every_default, ANON, SOCKS, UP_DOWN};
use crate::linux::net::guest_route::{path, Net, Path, SOCKS_DOWN};
use crate::pick::{pick, Route, NYM_DOWN};

#[test]
fn tor_with_net_anon_up_goes_to_net_anon_and_nowhere_else() {
    for nym in [0, SOCKS] {
        assert_eq!(path(choice(Some(TOR)), nym, ANON), Path::Tor(ANON));
    }
}

#[test]
fn tor_with_net_anon_down_waits_for_it_and_never_takes_nym() {
    for nym in [0, SOCKS] {
        let got = path(choice(Some(TOR)), nym, 0);
        assert!(matches!(got, Path::Wait(Net::Tor, _)), "nym={nym}: {got:?}");
    }
}

#[test]
fn nym_goes_to_net_socks5_at_its_own_port() {
    for anon in [0, ANON] {
        assert_eq!(path(choice(Some(NYM)), SOCKS, anon), Path::Nym(SOCKS));
        assert_eq!(pick(choice(Some(NYM)), SOCKS, anon), Route::Nym(SOCKS));
    }
}

#[test]
fn direct_keeps_a_guest_on_nym_and_waits_when_net_socks5_is_not_there() {
    for (nym, anon) in UP_DOWN {
        // A release build has no Direct: the byte is the Nym mixnet there.
        let route = if cfg!(feature = "direct-route") { Route::Direct } else { pick(choice(Some(NYM)), nym, anon) };
        assert_eq!(pick(choice(Some(DIRECT)), nym, anon), route);
        let down = if cfg!(feature = "direct-route") { SOCKS_DOWN } else { NYM_DOWN };
        let want = if nym != 0 { Path::Nym(nym) } else { Path::Wait(Net::Nym, down) };
        assert_eq!(path(choice(Some(DIRECT)), nym, anon), want, "anon={anon}");
    }
}

#[test]
fn an_unreadable_default_is_waited_for_and_never_becomes_nym() {
    for (nym, anon) in UP_DOWN {
        /* The pick of What route link does with it: Nym whenever net.socks5 runs. */
        assert_eq!(matches!(pick(choice(None), nym, anon), Route::Nym(_)), nym != 0);
        assert!(matches!(path(choice(None), nym, anon), Path::Wait(Net::Unread, _)), "{nym} {anon}");
    }
}

#[test]
fn only_the_tor_default_ever_reaches_net_anon() {
    for default in every_default() {
        for (nym, anon) in UP_DOWN {
            if matches!(path(choice(default), nym, anon), Path::Tor(_)) {
                assert_eq!(default, Some(TOR), "nym={nym} anon={anon}");
            }
        }
    }
}
