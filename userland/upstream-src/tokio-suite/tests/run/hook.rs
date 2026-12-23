// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! A NONOS program aborts on a panic (panic-strategy abort in
//! userland/x86_64-nonos-user.json), so a failed assertion ends the run
//! there. The hook writes the FAIL record and moves the place past the test
//! first, so the next resume goes on after it and does not count it a
//! CRASH.

use std::panic::PanicHookInfo;
use std::sync::Mutex;

use super::place::{self, Place};
use super::record;

/// The test that runs now, with its name, for the hook.
static CURRENT: Mutex<Option<(Place, String)>> = Mutex::new(None);

/// Name the test that runs now.
pub fn running(p: Place, name: &str) {
    if let Ok(mut slot) = CURRENT.lock() {
        *slot = Some((p, name.to_owned()));
    }
}

/// Put the hook in place, before the first test.
pub fn install() {
    let earlier = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let now = CURRENT.try_lock().ok().and_then(|mut slot| slot.take());
        match now {
            Some((p, name)) => failed(&p, &name, info),
            None => earlier(info),
        }
    }));
}

fn failed(p: &Place, name: &str, info: &PanicHookInfo<'_>) {
    let what = info
        .payload()
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| info.payload().downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic".to_owned());
    let at = info.location().map(|l| format!(" at {}:{}", l.file(), l.line())).unwrap_or_default();
    record::line(&format!("FAIL {name} ({}{at})", record::reason(&what)));
    let mut next = *p;
    next.at = next.at.saturating_add(1);
    next.running = false;
    next.counts.fail = next.counts.fail.saturating_add(1);
    place::write(&next);
}
