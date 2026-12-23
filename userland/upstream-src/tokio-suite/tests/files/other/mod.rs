// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The other tests of tokio.

#[path = "../../../../../vendor/tokio/tests/_require_full.rs"]
mod _require_full;
#[path = "../../../../../vendor/tokio/tests/coop_budget.rs"]
mod coop_budget;
#[path = "../../../../../vendor/tokio/tests/dump.rs"]
mod dump;
#[path = "../../../../../vendor/tokio/tests/tracing_sync.rs"]
mod tracing_sync;
#[path = "../../../../../vendor/tokio/tests/unwindsafe.rs"]
mod unwindsafe;
