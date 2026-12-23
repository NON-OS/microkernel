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
//! Naming the machine's audio when it cannot play.
//! An anti-clogging token request read: group 19, then the token, bare for
//! hunting and pecking and in its Anti-Clogging Token element for hash to
//! element. A token is taken only whole, from 1 to TOKEN_MAX octets, and
//! never past or short of its element.

use nonos_wifi_core::sae::frame::{parse_token_request, TOKEN_MAX};

const GROUP_19: [u8; 2] = [19, 0];

/// A body for hash to element: group 19, then element 255 extension `ext`
/// with `len` and `content`.
fn h2e(ext: u8, len: u8, content: &[u8]) -> Vec<u8> {
    [&GROUP_19[..], &[255, len, ext], content].concat()
}

#[test]
fn a_token_in_its_element_is_taken_whole_and_nothing_after_it() {
    let token = [7u8; 5];
    assert_eq!(parse_token_request(&h2e(93, 6, &token), true), Some(&token[..]));
    let trailing = [h2e(93, 6, &token), vec![0xee; 3]].concat();
    assert_eq!(parse_token_request(&trailing, true), Some(&token[..]), "the tail taken");
}

#[test]
fn a_token_element_that_is_not_one_or_holds_nothing_is_refused() {
    assert_eq!(parse_token_request(&h2e(92, 6, &[7; 5]), true), None, "another extension");
    let mut other_eid = h2e(93, 6, &[7; 5]);
    other_eid[2] = 221;
    assert_eq!(parse_token_request(&other_eid, true), None, "not an extension element");
    assert_eq!(parse_token_request(&h2e(93, 1, &[]), true), None, "an empty token");
    assert_eq!(parse_token_request(&[19, 0, 255, 1], true), None, "cut before its extension id");
}

#[test]
fn a_bare_token_is_at_most_token_max_octets() {
    let at = [&GROUP_19[..], &[1u8; TOKEN_MAX]].concat();
    assert_eq!(parse_token_request(&at, false).map(<[u8]>::len), Some(TOKEN_MAX));
    let past = [&GROUP_19[..], &[1u8; TOKEN_MAX + 1]].concat();
    assert_eq!(parse_token_request(&past, false), None);
}
