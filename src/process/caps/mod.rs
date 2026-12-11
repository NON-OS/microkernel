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

//! Per-pid capability authority.
//!
//! The PCB stored `Arc<CapabilityToken>` is the source of truth.
//! `caps_bits` is a derived bitmap cache so the cheap readers stay an
//! atomic load. Every mutator here mints a fresh token and updates
//! the cache under the same write lock through `authority::publish`.
//!
//! Token mint is fail-closed on the boot-session nonce: if the boot
//! singleton has not been initialized yet, `new_token` returns `None`
//! so no authority is silently bound to a zero nonce.
//!
//! Mutators are serialised by one lock. Each reads the bits it changes and
//! writes the result; two of them interleaved could publish a set built from
//! bits the other had already replaced (a grant reinstating what a revoke had
//! just removed). The gate never takes this lock.

pub(crate) mod authority;
mod calls;
pub(crate) mod epoch;
mod locked;
pub(crate) mod mint;
pub(crate) mod reissue;
pub(crate) mod rule;

pub use calls::{bits, declare, grant, has, install_spawn, mark_debug_withheld, revoke};
pub(crate) use calls::{carry_out, rebind_address_space};
pub(crate) use locked::{join_group, new_token};
