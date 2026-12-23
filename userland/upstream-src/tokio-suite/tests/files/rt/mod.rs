// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The rt tests of tokio.

#[path = "../../../../../vendor/tokio/tests/rt_common_before_park.rs"]
mod rt_common_before_park;
#[path = "../../../../../vendor/tokio/tests/rt_local.rs"]
mod rt_local;
#[path = "../../../../../vendor/tokio/tests/rt_metrics.rs"]
mod rt_metrics;
#[path = "../../../../../vendor/tokio/tests/rt_poll_callbacks.rs"]
mod rt_poll_callbacks;
#[path = "../../../../../vendor/tokio/tests/rt_shutdown_err.rs"]
mod rt_shutdown_err;
#[path = "../../../../../vendor/tokio/tests/rt_spawn_blocking.rs"]
mod rt_spawn_blocking;
#[path = "../../../../../vendor/tokio/tests/rt_time_start_paused.rs"]
mod rt_time_start_paused;
#[path = "../../../../../vendor/tokio/tests/rt_unstable_metrics.rs"]
mod rt_unstable_metrics;
#[path = "../../../../../vendor/tokio/tests/rt_worker_index.rs"]
mod rt_worker_index;
