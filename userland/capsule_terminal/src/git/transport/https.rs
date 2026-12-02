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
//! The git transport, over TLS.

extern crate alloc;

use nonos_route_link::Route;

use nonos_http::Url;

use super::with_credential::Credential;

pub struct Https {
    pub(super) remote: Url,
    pub(super) now: u64,
    /// The network every request of this transfer leaves through, read once
    /// so a transfer does not change route halfway.
    pub(super) route: Route,
    /// Why the last request failed, in the person's words, when there is
    /// more to say than its status: the route refused it, or the remote
    /// wanted a credential.
    pub(super) refused: Option<&'static str>,
    /// The credential the keyring released for this remote once a request
    /// was answered 401, sent with every later request of the transfer,
    /// which never leaves this host. Wiped when dropped.
    pub(super) credential: Credential,
}

impl Https {
    /// `now` is the wall clock the certificate is judged against. A caller
    /// that does not know the time passes zero, and every certificate then
    /// reads as expired, which is the safe direction to fail.
    pub fn new(remote: Url, now: u64) -> Https {
        Https { remote, now, route: Route::chosen(), refused: None, credential: Credential::new() }
    }

    /// The route the transfer goes over.
    pub fn route(&self) -> Route {
        self.route
    }

    /// Why a connection was refused, in words the person can act on.
    pub fn refusal(&self) -> Option<&'static str> {
        self.refused
    }
}
