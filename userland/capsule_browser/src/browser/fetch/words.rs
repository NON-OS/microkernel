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

//! What the reader is told when a page could not be fetched.
//!
//! A fetch stops with a short code ("connect failed", "timed out", "socks
//! auth rejected"), and the error page and the status line showed that code
//! as it was: a reader was told "send failed" with no word of what had sent
//! what, or whether to wait, retry or look elsewhere. The codes stay, since
//! the retry rule reads them (`retryable_error`), and each is said here as
//! one plain sentence that names what happened and what to do, on the way
//! the request took. A code that is already a sentence (a network
//! refusal, the words of route_link) is said as it is, with a capital and a stop.
//!
//! Pure; the proofs hold every code to a sentence.

use alloc::format;
use alloc::string::String;

use super::budget::budget;
use crate::browser::net::mixnet::Way;

/// The sentence for a fetch of `host` that stopped with `code`, having left
/// (or been about to leave) by `way`.
pub fn words(code: &str, way: Way, host: &str) -> String {
    let host = if host.is_empty() { "the site" } else { host };
    let proxy = service(way);
    /* A sentence begins with the name of the service, or with a capital. */
    let lead = if way.proxied() { proxy } else { "The SOCKS proxy you set" };
    let net = way.network();
    match code {
        "connect failed" => format!(
            "{host} did not accept a connection: it may be down, or the address may be wrong. \
             Try again later."
        ),
        "dns failed" => {
            format!("No address was found for {host}. Check the spelling of the address.")
        }
        "dns refused" => format!(
            "The DNS server would not look up {host}: it refused or failed the request, so \
             the name may well exist. Try again later, or choose Nym or Tor, which look names \
             up at their exit."
        ),
        "dns unreachable" => format!(
            "Name lookup is not answering: no DNS server is reachable, so {host} could not be \
             looked up. Check the network connection, or choose Nym or Tor, which look names \
             up at their exit."
        ),
        "dns bad answer" => format!(
            "The name lookup for {host} came back with an answer that failed its check, so \
             nothing was sent to it. Try again later."
        ),
        "dns no resolver" => format!(
            "This network has not named a DNS server, so {host} was not looked up and nothing \
             was sent. Reconnect to the network, or choose Nym or Tor, which look names up at \
             their exit."
        ),
        "dns not running" => format!(
            "Name lookup is not running on this computer, so {host} was not looked up and \
             nothing was sent. Restart this computer if it keeps happening."
        ),
        "timed out" if way.proxied() => format!(
            "No answer came back through {} in {}. The site, its exit or the network may be \
             down; try again later.",
            net.in_text(),
            span(budget(net).silent_ms)
        ),
        "timed out" => format!(
            "{host} did not answer in {}. It may be down or overloaded; try again later.",
            span(budget(net).silent_ms)
        ),
        "stalled" => format!("{host} stopped sending part way through. Reload to try again."),
        "too slow" => format!(
            "{host} was still sending after {}, too slowly to finish. Try again on a faster \
             connection.",
            span(budget(net).total_ms)
        ),
        "kept connection dead" => format!(
            "The connection kept open to {host} had been closed, and a new one did not start. \
             Reload to try again."
        ),
        "send failed" | "socks hello failed" | "socks connect failed" if way.proxied() => format!(
            "{lead} stopped taking the request. Try again; if it keeps happening, it may have \
             stopped running."
        ),
        "send failed" => {
            format!("The connection to {host} broke while the request was being sent. Try again.")
        }
        "socks hello failed" | "socks connect failed" => String::from(
            "The SOCKS proxy you set did not take the request. Check that it is running, or \
             turn it off by typing: proxy off",
        ),
        "socks auth rejected" => String::from(
            "The SOCKS proxy you set asks for a password, which this browser cannot give. Turn \
             it off by typing: proxy off",
        ),
        "socks target rejected" => {
            String::from("That host name is too long to send through a SOCKS proxy.")
        }
        "bad socks response" => String::from(
            "The proxy answered with something that is not SOCKS5, so nothing was sent.",
        ),
        "socks connect rejected" if way.proxied() => format!(
            "Could not reach {host} through {}. Check your network connection and route status, then reload.",
            net.in_text(),
        ),
        "socks connect rejected" => format!("{lead} refused to connect to {host}."),
        other => {
            site::words(other, host).unwrap_or_else(|| exit::words(other, way, host, proxy, lead))
        }
    }
}

/// The error page for a response of `host` by `way` that ran past its
/// whole budget still coming: how much had come of how much, and that
/// it was slow rather than stopped.
pub fn too_slow(way: Way, host: &str, got: usize, of: Option<u64>) -> String {
    let host = if host.is_empty() { "the site" } else { host };
    let came = match of {
        Some(n) => format!("{got} of the {n} bytes it declared had come"),
        None => format!("{got} bytes had come"),
    };
    format!(
        "{host} was still sending after {}, too slowly to finish: {came}. Try again on a faster \
         connection.",
        span(budget(way.network()).total_ms)
    )
}

#[path = "words_say.rs"]
mod say;
pub use say::sentence;
use say::{service, span};

#[path = "words_exit.rs"]
mod exit;
#[path = "words_site.rs"]
mod site;
