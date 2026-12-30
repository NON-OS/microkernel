/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The bound on each call the record's store makes to vfs.

use nonos_app_skeleton::clients::vfs;

/// Bound every vfs call of this process to `ms`, from now on. A call with
/// no bound waits for ever, and a caller in the High band (net.core) then
/// waits behind every runnable Normal program; bounded, a store too busy
/// to answer is a record not read this time, and the caller tries later.
pub fn bound_store_calls(ms: u64) {
    vfs::set_deadline_ms(ms);
}
