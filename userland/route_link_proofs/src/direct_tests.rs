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

//! Contacts that can only leave directly: the time server net.ntp asks at
//! boot, the Terminal ping and its lookups in the clear. Each is made only
//! when Direct is the default, which is exactly when `pick` goes direct.

use crate::route_choice::choice;
use nonos_policy_proto::route::{DIRECT, NYM, TOR};

use crate::direct_only::direct_refused;
use crate::pick::{pick, Route};

#[test]
fn only_direct_lets_a_direct_contact_through() {
    let defaults = core::iter::once(None).chain((0..=u8::MAX).map(Some));
    for default in defaults {
        let allowed = direct_refused(choice(default)).is_none();
        assert_eq!(
            allowed,
            default == Some(DIRECT) && cfg!(feature = "direct-route"),
            "{default:?}"
        );
        /* The same answer pick gives, whichever networks are running. */
        for (nym, anon) in [(0, 0), (7, 0), (0, 9), (7, 9)] {
            assert_eq!(allowed, pick(choice(default), nym, anon) == Route::Direct, "{default:?}");
        }
    }
}

#[test]
fn time_sync_is_skipped_unless_direct_and_says_why() {
    /* The NTP decision at boot, for each default the store can hold. */
    /* Direct lets it through in a build that has it; a release build says
     * why the Direct byte does not. */
    let carries_direct = cfg!(feature = "direct-route");
    match direct_refused(choice(Some(DIRECT))) {
        None => assert!(carries_direct),
        Some(why) => assert!(!carries_direct && why.contains("does not carry Direct"), "{why}"),
    }
    let nym = direct_refused(choice(Some(NYM))).unwrap_or_default();
    assert!(nym.contains("Nym mixnet") && nym.contains("anonymous"), "{nym}");
    let tor = direct_refused(choice(Some(TOR))).unwrap_or_default();
    assert!(tor.contains("Tor") && tor.contains("anonymous"), "{tor}");
    /* Run before the store is up: unreadable is the default, the mixnet. */
    let unread = direct_refused(choice(None)).unwrap_or_default();
    assert!(unread.contains("could not be read") && unread.contains("Nym mixnet"), "{unread}");
    let unknown = direct_refused(choice(Some(200))).unwrap_or_default();
    assert!(unknown.contains("Nym mixnet"), "{unknown}");
}

#[test]
fn every_refusal_is_one_plain_line() {
    let defaults = core::iter::once(None).chain((0..=u8::MAX).map(Some));
    for why in defaults.filter_map(|d| direct_refused(choice(d))) {
        assert!(!why.is_empty() && why.is_ascii() && !why.contains('\n'), "{why}");
    }
}
