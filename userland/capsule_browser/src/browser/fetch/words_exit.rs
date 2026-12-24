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

//! The fetch error sentences for codes from the exit or the proxy a
//! request went through, and any other code said as a sentence.

use alloc::format;
use alloc::string::String;

use super::super::closed::EXIT_CLOSED;
use super::super::exits::EXIT_SILENT;
use super::super::open::NO_STREAM;
use super::super::proxy_fault::{
    NOT_READY, PROXY_ENDED, PROXY_FULL, PROXY_GARBLED, PROXY_GONE, PROXY_LOST,
};
use super::super::socks::hold::HOLD_MS;
use super::{sentence, span};
use crate::browser::net::mixnet::{Network, Way};

/// The sentence for a fetch of `host` that stopped with `code` at the
/// exit or the proxy, having left by `way`; any other code as a sentence.
pub(super) fn words(code: &str, way: Way, host: &str, proxy: &str, lead: &str) -> String {
    let net = way.network();
    match code {
        /* net.socks5 answers the CONNECT before the exit has tried the
         * host, so a name the Nym exit could not resolve, or a host it
         * could not reach, arrives as this close. */
        EXIT_CLOSED if net == Network::Nym => format!(
            "The Nym exit closed the connection to {host} before any answer came: it could not \
             resolve or reach the site, or the site refuses the mixnet. Check the address, or try \
             again later."
        ),
        EXIT_CLOSED if way.proxied() => format!(
            "The exit closed the connection to {host} before any answer came. The site may \
             refuse visitors from the {}; try again later.",
            net.label()
        ),
        EXIT_CLOSED => format!("{host} closed the connection before answering."),
        PROXY_GONE => format!(
            "{lead} is no longer running where this page reached it: it was stopped or \
             restarted. Reload to try again."
        ),
        PROXY_LOST => format!(
            "{lead} was restarted and no longer holds this connection. Reload to try again."
        ),
        PROXY_GARBLED => format!(
            "{lead} sent an answer the browser cannot read, so the page was dropped. Reload to \
             try again."
        ),
        PROXY_ENDED => format!(
            "{lead} ended the connection before it was set up. It may be starting or \
             restarting; try again in a moment."
        ),
        NOT_READY => format!(
            "{} did not finish connecting in {}, so nothing was sent, by it or any other way. \
             Settings, Network says whether it is still starting; try again in a moment.",
            capital(net.in_text()),
            span(HOLD_MS)
        ),
        PROXY_FULL => format!(
            "{lead} was serving as many connections as it can for {}. Close other programs \
             using {}, or try again later.",
            span(HOLD_MS),
            net.in_text()
        ),
        EXIT_SILENT => String::from(
            "Nym exits are not answering right now; try Tor. net.socks5 walked away from \
             exits that did not answer, and none of those tried after them answered either.",
        ),
        NO_STREAM => format!(
            "Every connection this browser may hold through {proxy} is in use. Try again in a \
             moment."
        ),
        "the page could not be fetched" => String::from(
            "The page could not be fetched, and the browser has no more detail. Reload to try \
             again.",
        ),
        other => sentence(other),
    }
}

/// `text` with its first letter a capital, to begin a sentence.
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}
