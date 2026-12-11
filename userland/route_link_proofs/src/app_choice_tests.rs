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

//! The network of an app over the system default: the route its grant names
//! wins, Nym or Tor, and an app that names none, a service no switch
//! covers, or a store that did not answer takes the default as before.

use nonos_policy_proto::apps::routes::{with_route, ALL_DEFAULT, NYM, TOR};
use nonos_policy_proto::apps::{BROWSER, WALLET};
use nonos_policy_proto::route;

use crate::route_choice::{choice, Choice, Chosen, How};
use crate::route_choice_app::choice_for;

fn every_default() -> impl Iterator<Item = Option<u8>> {
    core::iter::once(None).chain((0..=u8::MAX).map(Some))
}

#[test]
fn an_app_route_wins_over_every_default() {
    let routes = with_route(with_route(ALL_DEFAULT, BROWSER, TOR), WALLET, NYM);
    for d in every_default() {
        assert_eq!(choice_for(d, Some(routes), b"app.browser"), Chosen { choice: Choice::Tor, how: How::Stored });
        assert_eq!(choice_for(d, Some(routes), b"app.nonos_wallet"), Chosen { choice: Choice::Nym, how: How::Stored });
    }
}

#[test]
fn no_app_route_is_the_default_exactly() {
    let routes = with_route(ALL_DEFAULT, BROWSER, TOR);
    for d in every_default() {
        assert_eq!(choice_for(d, Some(routes), b"app.store"), choice(d), "an app on the default");
        assert_eq!(choice_for(d, Some(routes), b"app.terminal"), choice(d), "no switch of its own");
        assert_eq!(choice_for(d, None, b"app.browser"), choice(d), "routes unread");
    }
}

#[test]
fn an_app_route_is_never_direct() {
    for routes in [0u64, 0x5555, 0xAAAA, 0x9999] {
        for d in every_default() {
            let got = choice_for(d, Some(routes), b"app.browser");
            assert!(!got.choice.is_direct() || d == Some(route::DIRECT), "{routes:#x} {d:?}");
        }
    }
}
