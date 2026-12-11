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
//! Whether a domain is a public suffix, by the Public Suffix List
//! (suffix/rules.txt, built by scripts/gen_public_suffix.py; SOURCE.txt
//! names the version). Pure, and proven on the host
//! (capsule_browser_proofs::cookie_suffix_tests).
//!
//! Without it a Domain of "co.uk" set from a.co.uk was a domain cookie sent
//! to every host under co.uk (NKA-2026-096); only a single label was
//! refused. The rules are ASCII, an internationalised label in punycode.

const RULES: &str = include_str!("suffix/rules.txt");

/// Whether `domain` (lower case, no leading dot) is a public suffix.
pub fn is_public_suffix(domain: &str) -> bool {
    suffix_in(RULES, domain)
}

/// The algorithm of the list over `rules`: an exception rule ("!www.ck") makes
/// its domain registrable; a rule names a suffix, and a wildcard ("*.ck")
/// every domain one label under its parent; a single label no rule names
/// is a suffix by the default rule of the list "*".
pub fn suffix_in(rules: &str, domain: &str) -> bool {
    if rules.lines().any(|l| l.strip_prefix('!') == Some(domain)) {
        return false;
    }
    if rules.lines().any(|l| l == domain) {
        return true;
    }
    match domain.split_once('.') {
        None => true,
        Some((_, parent)) => rules.lines().any(|l| l.strip_prefix("*.") == Some(parent)),
    }
}
