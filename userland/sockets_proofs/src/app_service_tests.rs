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

//! Which app a caller is, for the network its grant names: by the pid its
//! service is registered under, never by what the caller says.

#[path = "../../capsule_net_sockets/src/server/handlers/app_service.rs"]
mod app_service;

use app_service::service_of;

fn registry(names: &'static [(&'static [u8], u32)]) -> impl Fn(&[u8]) -> Option<u32> {
    move |s| names.iter().find(|(n, _)| *n == s).map(|(_, p)| *p)
}

#[test]
fn a_caller_is_the_app_registered_under_its_pid() {
    let r = registry(&[(b"app.browser", 40), (b"app.nonos_wallet", 41), (b"app.video_player", 42)]);
    assert_eq!(service_of(40, &r), Some(&b"app.browser"[..]));
    assert_eq!(service_of(41, &r), Some(&b"app.nonos_wallet"[..]));
    assert_eq!(service_of(42, &r), Some(&b"app.video_player"[..]));
}

#[test]
fn a_caller_that_is_no_app_or_pid_0_is_none() {
    let r = registry(&[(b"app.browser", 40), (b"app.terminal", 43)]);
    assert_eq!(service_of(43, &r), None, "the Terminal has no switch of its own");
    assert_eq!(service_of(99, &r), None);
    assert_eq!(service_of(0, registry(&[(b"app.browser", 0)])), None);
}
