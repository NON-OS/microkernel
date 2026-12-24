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

//! A page load's line is kept whole at about:loads, the person's own page,
//! and the log is given a copy with the site put as "a site": wherever the
//! line names it, at the start and in the reason.

use crate::browser::fetch::load_log::{line_host, log_copy};

const LOAD_LOG: &str = include_str!("../../../capsule_browser/src/browser/fetch/load_log.rs");
const TICK: &str = include_str!("../../../capsule_browser/src/browser/fetch/tick.rs");

#[test]
fn the_log_copy_names_no_site() {
    let line = "[BROWSER] shop.example: tls failed (tls handshake refused): shop.example refused \
                the secure connection after 2 s, 4 KB in, over Tor";
    let copy = log_copy(line);
    assert!(!copy.contains("shop.example"), "{copy}");
    assert!(copy.starts_with("[BROWSER] a site: tls failed"), "{copy}");
    assert!(copy.contains("a site refused the secure connection"), "{copy}");
    assert!(copy.ends_with("after 2 s, 4 KB in, over Tor"), "how it ended is kept");
    assert_eq!(line_host(line), Some("shop.example"), "the kept line keeps its site");
}

#[test]
fn a_line_with_no_site_is_given_as_it_is() {
    for line in ["[BROWSER] tls flight refused bytes 0", "[BROWSER] : shown before its styles"] {
        assert_eq!(log_copy(line), line);
    }
}

#[test]
fn the_log_is_given_only_the_copy() {
    assert!(LOAD_LOG.contains("    w.trace(log_copy(line).as_bytes());\n    keep(line);"));
    assert_eq!(LOAD_LOG.matches("w.trace(").count(), 1, "one line to the log, the copy");
    assert!(TICK.contains("debug_line(super::load_log::log_copy(&line).as_ref());"));
    assert_eq!(TICK.matches("debug_line(").count(), 1);
}
