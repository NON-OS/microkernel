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

//! Whether one backend's disk is the NONOS disk, and where its parts lie.

use super::boot_rule::asks;
use super::found::Found;
use super::gpt::{self, holds, Booted, Layout, FIXED};
use super::kind::Kind;
use super::seen::Seen;
use super::{backend::Backend, capacity::capacity_on, fit::sectors_fit, read::head};

/// The store's and the plan's magics, as vfs and `blockfs_volume` write
/// them at their first sectors.
const STORE_MAGIC: &[u8; 8] = b"NONOSTR1";
const PLAN_MAGIC: &[u8; 8] = b"NONOSDP1";

/// What `backend`'s disk is, and what was seen on it, which select.rs says
/// on the log. Where the store and plan are looked for is gpt/layout.rs's.
pub(super) fn identify(backend: Backend, boot: Option<&Booted>) -> (Found, Seen) {
    let sectors = match capacity_on(backend) {
        Ok(s) => s,
        Err(e) => return (Found::of(e), Seen::NoSize(e)),
    };
    if sectors <= FIXED.store.first {
        return (Found::Absent, Seen::TooSmall(sectors));
    }
    if !sectors_fit(backend) {
        return (Found::Absent, Seen::NotFiveTwelve(sectors));
    }
    let (layout, named_boot) = match gpt::table(backend, sectors, boot) {
        Ok((t, named)) => (gpt::layout(t), named),
        Err(e) => return (Found::of(e), Seen::NoTable(sectors, e)),
    };
    let Layout::At { places, entries, named, shown } = layout else {
        return (Found::Absent, Seen::Crossed(sectors));
    };
    // On a disk that holds another system no fixed sector stands in for a
    // partition its table does not name.
    if (backend.disk.by_table)() && !(named && places.data.is_some()) {
        return (Found::Absent, Seen::Unplaced(sectors));
    }
    // A stick on a boot from an internal disk, or the reverse, is never the
    // boot disk, whatever its table copies (boot_rule.rs).
    let usb_row = backend.kind() == Kind::UsbMsc;
    let boot = boot.is_some_and(|b| named_boot && holds(&entries, &b.guid) && asks(usb_row, b.usb));
    let tools = gpt::tools(&entries);
    let kept = || Found::Layout { places, tools, boot };
    let store = head(backend, places.store.first);
    let at = (sectors, places.store.first);
    let seen = |plan| Seen::At { at, got: store, plan, gpt: named, boot, shown };
    match store {
        Ok(h) if &h == STORE_MAGIC => return (kept(), seen(None)),
        Err(e) => return (Found::of(e), seen(None)),
        Ok(_) if sectors <= places.plan.first => return (Found::Absent, seen(None)),
        Ok(_) => {}
    }
    let plan = head(backend, places.plan.first);
    let found = match plan {
        Ok(h) if &h == PLAN_MAGIC => kept(),
        Ok(_) => Found::Absent,
        Err(e) => Found::of(e),
    };
    (found, seen(Some(plan)))
}
