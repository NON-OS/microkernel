// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The sync tests of tokio.

#[path = "../../../../../vendor/tokio/tests/sync_broadcast_weak.rs"]
mod sync_broadcast_weak;
#[path = "../../../../../vendor/tokio/tests/sync_errors.rs"]
mod sync_errors;
#[path = "../../../../../vendor/tokio/tests/sync_mpsc_weak.rs"]
mod sync_mpsc_weak;
#[path = "../../../../../vendor/tokio/tests/sync_once_cell.rs"]
mod sync_once_cell;
#[path = "../../../../../vendor/tokio/tests/sync_panic.rs"]
mod sync_panic;
#[path = "../../../../../vendor/tokio/tests/sync_semaphore.rs"]
mod sync_semaphore;
#[path = "../../../../../vendor/tokio/tests/sync_semaphore_owned.rs"]
mod sync_semaphore_owned;
#[path = "../../../../../vendor/tokio/tests/sync_set_once.rs"]
mod sync_set_once;
