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

//! The pool address the Shield answers with: a whole nox1 address
//! of 2,009 characters, as the pool core writes it, and a fingerprint of ten
//! base32 characters, from a reply that succeeded.

use shield_wire::STATUS_OK;

use crate::shield::pool_reply::{pool_from, pool_text_ok, PoolAddress, NO_POOL};

const FINGERPRINT: &str = "dvtacukdr7";

fn pool() -> String {
    format!("nox1{}", "q7".repeat(1002) + "a")
}

fn body(address: &str, fingerprint: &str) -> String {
    format!("status=ok\naddress={address}\nfingerprint={fingerprint}")
}

#[test]
fn a_pool_reply_gives_the_address_and_its_check_code() {
    let want = PoolAddress { text: pool(), code: String::from("dvta cukd r7wi 2kqx zslf") };
    assert_eq!(pool().len(), 2009);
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
    refused(&p[..2008]);
    refused(&format!("{p}a"));
    refused(&p.replacen("nox1", "nox2", 1));
    refused(&p.replacen("nox1", "nonos1", 1));
    refused(&p.replacen('q', "1", 1));
    refused(&p.to_ascii_uppercase());
    refused(&format!(" {}", &p[..2008]));
}

#[test]
fn a_short_long_garbled_or_foreign_fingerprint_is_refused() {
    let refused = |f: &str| assert_eq!(pool_from(STATUS_OK, &body(&pool(), f)), Err(NO_POOL));
    refused(&FINGERPRINT[..9]);
    refused(&format!("{FINGERPRINT}a"));
    refused("dvtacukdr1");
    refused("DVTACUKDR7");
    /* Another address's: the two parts of the answer do not belong together. */
    refused("lymj7htytp");
}

#[test]
fn only_a_whole_pool_address_passes_the_shape_check() {
    assert!(pool_text_ok(&pool()));
    assert!(!pool_text_ok(""));
    assert!(!pool_text_ok("nox1"));
    assert!(!pool_text_ok(&format!("nonos1{}", "a".repeat(2005))));
}
