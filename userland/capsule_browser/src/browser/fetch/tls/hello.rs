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

use crate::browser::fetch::types::{Fetch, Phase, TlsCtx, TlsWhy};
use crate::browser::fetch::wire::Wire;
use crate::browser::tls13;

/// Send the ClientHello on a connection that has just been accepted, once
/// the clock can judge the certificate that answers it (clock.rs).
pub(in crate::browser::fetch) fn hello<W: Wire>(w: &mut W, f: &mut Fetch) {
    let now = w.rtc_now();
    if !super::clock::can_judge(now) {
        f.tls_why = Some(TlsWhy::Clock(now));
        return f.stop("tls handshake refused");
    }
    // Tor's link hello, the one the browser has always sent: the
    // fingerprint a site reads stays the same until the browser has a
    // capture of its own to match.
    let Some(cf) = tls13::client_flight_link(f.url.host.as_bytes()) else {
        return f.stop("tls init failed");
    };
    if w.send(f.handle, &cf.record).is_err() {
        return f.stop("send failed");
    }
    f.tls = Some(TlsCtx::new(cf, now));
    f.phase = Phase::TlsFlight;
}
