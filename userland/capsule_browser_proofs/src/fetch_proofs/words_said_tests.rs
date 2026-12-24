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

//! What particular sentences say: a close names whoever closed, a timeout
//! says how long was waited, and a written sentence keeps its words.

use super::{NYM, TOR};
use crate::browser::fetch::closed::EXIT_CLOSED;
use crate::browser::fetch::proxy_fault::{NOT_READY, PROXY_GONE, PROXY_LOST};
use crate::browser::fetch::words::{sentence, words};
use crate::browser::net::mixnet::Way;
use nonos_route_link::ONION_NEEDED;

#[test]
fn a_close_names_whoever_closed() {
    let exit = words(EXIT_CLOSED, TOR, "example.org");
    assert!(exit.starts_with("The exit closed") && exit.contains("Tor"), "{exit}");
    let nym = words(EXIT_CLOSED, NYM, "example.org");
    assert!(
        nym.contains("could not resolve or reach"),
        "a Nym exit's failed lookup arrives as a close: {nym}"
    );
    let restarted = words(PROXY_LOST, TOR, "example.org");
    assert!(restarted.starts_with("net.anon was restarted"), "{restarted}");
    let gone = words(PROXY_GONE, NYM, "example.org");
    assert!(gone.starts_with("net.socks5 is no longer running"), "{gone}");
    assert!(!words(PROXY_LOST, NYM, "example.org").contains("exit"), "the exit is not blamed");
}

#[test]
fn a_timeout_says_how_long_was_waited_on_the_way_taken() {
    let direct = words("timed out", Way::Direct, "example.org");
    assert!(direct.contains("12 seconds"), "{direct}");
    let nym = words("timed out", NYM, "example.org");
    assert!(nym.contains("Nym mixnet") && nym.contains("3 minutes"), "{nym}");
    let tor = words("timed out", TOR, "example.org");
    assert!(tor.contains("Tor") && tor.contains("30 seconds"), "{tor}");
    let waited = words(NOT_READY, TOR, "example.org");
    assert!(waited.contains("did not finish connecting in 3 minutes"), "{waited}");
    assert!(waited.contains("nothing was sent, by it or any other way"), "{waited}");
    assert!(waited.contains("Settings, Network says whether it is still starting"), "{waited}");
}

#[test]
fn a_sentence_already_written_is_kept_with_a_capital_and_a_stop() {
    assert_eq!(
        sentence(ONION_NEEDED),
        "A .onion address is reached only over Tor, through net.anon, which is not running."
    );
    assert_eq!(sentence("Done."), "Done.");
    assert_eq!(sentence(""), ".");
}
