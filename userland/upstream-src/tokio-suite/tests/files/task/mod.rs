// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The task tests of tokio.

#[path = "../../../../../vendor/tokio/tests/join_handle_panic.rs"]
mod join_handle_panic;
#[path = "../../../../../vendor/tokio/tests/task_builder.rs"]
mod task_builder;
#[path = "../../../../../vendor/tokio/tests/task_hooks.rs"]
mod task_hooks;
#[path = "../../../../../vendor/tokio/tests/task_id.rs"]
mod task_id;
#[path = "../../../../../vendor/tokio/tests/task_local.rs"]
mod task_local;
#[path = "../../../../../vendor/tokio/tests/task_trace_self.rs"]
mod task_trace_self;
