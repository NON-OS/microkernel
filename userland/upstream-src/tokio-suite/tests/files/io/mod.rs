// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The io tests of tokio.

#[path = "../../../../../vendor/tokio/tests/duplex_stream.rs"]
mod duplex_stream;
#[path = "../../../../../vendor/tokio/tests/io_async_read.rs"]
mod io_async_read;
#[path = "../../../../../vendor/tokio/tests/io_mem_stream.rs"]
mod io_mem_stream;
#[path = "../../../../../vendor/tokio/tests/io_repeat.rs"]
mod io_repeat;
#[path = "../../../../../vendor/tokio/tests/io_sink.rs"]
mod io_sink;
#[path = "../../../../../vendor/tokio/tests/io_util_empty.rs"]
mod io_util_empty;
#[path = "../../../../../vendor/tokio/tests/io_write_int.rs"]
mod io_write_int;
