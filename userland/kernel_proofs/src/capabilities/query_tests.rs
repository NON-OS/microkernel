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

//! The token queries the syscall gate asks of a verified token: which
//! capabilities it grants and whether it is still in date. The host clock
//! reads 0 ms, so an expiry of 0 has passed and every later one has not.

use super::{Capability, CapabilityToken};

fn token(caps: &[Capability], expires_at_ms: Option<u64>) -> CapabilityToken {
    let mut t = CapabilityToken::with_caps(caps);
    t.expires_at_ms = expires_at_ms;
    t
}

#[test]
fn a_token_grants_exactly_the_capabilities_it_carries() {
    let t = token(&[Capability::IPC, Capability::Memory], None);
    assert!(t.grants(Capability::IPC));
    assert!(t.grants(Capability::Memory));
    assert!(!t.grants(Capability::Admin));
    assert!(t.grants_all(&[Capability::IPC, Capability::Memory]));
    assert!(!t.grants_all(&[Capability::IPC, Capability::Admin]));
    assert!(!token(&[], None).grants(Capability::IPC));
}

#[test]
fn only_an_expiry_still_ahead_of_the_clock_is_in_date() {
    assert!(token(&[Capability::IPC], None).not_expired());
    assert!(!token(&[Capability::IPC], Some(0)).not_expired());
    assert!(token(&[Capability::IPC], Some(1)).not_expired());
    assert!(token(&[Capability::IPC], Some(u64::MAX)).not_expired());
}

#[test]
fn a_valid_token_is_in_date_and_grants_something() {
    assert!(token(&[Capability::IPC], None).is_valid());
    assert!(!token(&[Capability::IPC], Some(0)).is_valid());
    assert!(!token(&[], None).is_valid());
}
