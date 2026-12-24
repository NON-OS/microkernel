// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The value of one cargo build, held in a static for the hooks cargo
//! calls as plain `fn`s (cargo_rustc.rs). A build takes the slot, the
//! hooks read it while the build runs, and the slot is empty again when
//! the build ends, by any path, so the next build of the same process
//! starts from nothing of the last. One build holds it at a time.

use std::sync::{Arc, Mutex, PoisonError};

/// One value at a time, `None` between builds.
pub struct Slot<T>(Mutex<Option<Arc<T>>>);

/// The slot held for one build; dropping it empties the slot.
#[must_use]
pub struct Held<'a, T>(&'a Slot<T>);

impl<T> Slot<T> {
    pub const fn new() -> Self {
        Slot(Mutex::new(None))
    }

    /// The slot holding `value` until the returned guard drops; refused
    /// while another build holds it, or after a holder panicked.
    pub fn hold(&self, value: T) -> Result<Held<'_, T>, String> {
        let mut now = self.0.lock().map_err(|_| "the cargo slot after a panic".to_string())?;
        if now.is_some() {
            return Err("a cargo build already runs in this process (EBUSY)".to_string());
        }
        *now = Some(Arc::new(value));
        Ok(Held(self))
    }

    /// The value of the build that runs now; None between builds or after
    /// a holder panicked.
    pub fn get(&self) -> Option<Arc<T>> {
        self.0.lock().ok().and_then(|now| now.clone())
    }
}

impl<T> Drop for Held<'_, T> {
    fn drop(&mut self) {
        // Emptied even after a panic: no later build reads this one.
        *self.0 .0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

#[cfg(test)]
#[path = "slot_tests.rs"]
mod tests;
