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

// Clock shim: token expiry consults `crate::time::timestamp_millis`. The
// authorization proofs use non-expiring tokens, so the value is 0; the
// expiry branch is proven separately with explicit timestamps. A test that
// runs a kernel clock reader sets its own thread clock with `set_millis`.
#[cfg(test)]
thread_local! {
    static NOW_MS: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
}

#[cfg(test)]
pub fn set_millis(ms: u64) {
    NOW_MS.with(|n| n.set(ms));
}

pub fn timestamp_millis() -> u64 {
    #[cfg(test)]
    return NOW_MS.with(core::cell::Cell::get);
    #[cfg(not(test))]
    0
}

/// The rate the x86_64 timer converts by.
#[path = "tsc_rate/mod.rs"]
mod tsc_rate;
