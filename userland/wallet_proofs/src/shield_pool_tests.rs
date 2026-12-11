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

//! The pool address the Shield answers with: a whole nonos1 address
//! of 2,011 characters, as the pool core writes it, and a fingerprint of ten
//! base32 characters, from a reply that succeeded.

use shield_wire::STATUS_OK;

use crate::shield::pool_reply::{pool_from, pool_text_ok, PoolAddress, NO_POOL};

const FINGERPRINT: &str = "lymj7htytp";

fn pool() -> String {
    format!("nonos1{}", "q7".repeat(1002) + "a")
}

fn body(address: &str, fingerprint: &str) -> String {
    format!("status=ok\naddress={address}\nfingerprint={fingerprint}")
}

#[test]
fn a_pool_reply_gives_the_address_and_its_fingerprint() {
    let want = PoolAddress { text: pool(), fingerprint: String::from(FINGERPRINT) };
    assert_eq!(pool().len(), 2011);
    assert_eq!(pool_from(STATUS_OK, &body(&pool(), FINGERPRINT)), Ok(want));
}

#[test]
fn a_failed_reply_or_a_missing_field_is_refused() {
    let refused = |status: i32, b: &str| assert_eq!(pool_from(status, b), Err(NO_POOL));
    refused(STATUS_OK + 1, &body(&pool(), FINGERPRINT));
    refused(STATUS_OK, "");
    refused(STATUS_OK, &format!("address={}", pool()));
    refused(STATUS_OK, &format!("fingerprint={FINGERPRINT}"));
}

#[test]
fn a_cut_long_or_garbled_address_is_refused() {
    let refused = |a: &str| assert_eq!(pool_from(STATUS_OK, &body(a, FINGERPRINT)), Err(NO_POOL));
    let p = pool();
    refused(&p[..2010]);
    refused(&format!("{p}a"));
    refused(&p.replacen("nonos1", "nonos2", 1));
    refused(&p.replacen("nonos1", "nox1aa", 1));
    refused(&p.replacen('q', "1", 1));
    refused(&p.to_ascii_uppercase());
    refused(&format!(" {}", &p[..2010]));
}

#[test]
fn a_short_long_or_garbled_fingerprint_is_refused() {
    let refused = |f: &str| assert_eq!(pool_from(STATUS_OK, &body(&pool(), f)), Err(NO_POOL));
    refused(&FINGERPRINT[..9]);
    refused(&format!("{FINGERPRINT}a"));
    refused("lymj7htyt1");
    refused("LYMJ7HTYTP");
}

#[test]
fn only_a_whole_pool_address_passes_the_shape_check() {
    assert!(pool_text_ok(&pool()));
    assert!(!pool_text_ok(""));
    assert!(!pool_text_ok("nonos1"));
    assert!(!pool_text_ok(&format!("nox1{}", "a".repeat(2005))));
}
