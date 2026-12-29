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

//! Taking a device back out of its domain.
//!
//! The context entry is cleared and the caches dropped before the binding is
//! forgotten, so at no point does the kernel believe a device is detached
//! while the hardware still translates for it. If the invalidation fails the
//! binding is kept, because a device whose stale translations may still be
//! live has not actually been detached.

use super::super::globals::is_enforcing;
use super::super::globals::state::STATE;
use super::super::tables::root::clear_context;
use super::super::types::VtdError;
use super::super::unit::invalidate::invalidate_all_units;
use super::super::unit::report::probed;
use super::bdf_to_source_id::bdf_to_source_id;
use super::release_time::Took;
use crate::sys::serial::Line;

pub fn unmap_device(bus: u8, device: u8, function: u8) -> Result<(), VtdError> {
    if !is_enforcing() {
        return Err(VtdError::NotEnforcing);
    }
    probed().ok_or(VtdError::NotPresent)?;
    let source = bdf_to_source_id(bus, device, function);

    let began = crate::time::timestamp_millis();
    let mut state = STATE.lock();
    let held = crate::time::timestamp_millis();
    if !state.bindings.iter().any(|binding| binding.source == source) {
        return Err(VtdError::DeviceNotAttached);
    }
    clear_context(source)?;
    let cleared = crate::time::timestamp_millis();
    let dropped = invalidate_all_units();
    let took = Took::between(began, held, cleared, crate::time::timestamp_millis());
    if took.slow() {
        say_slow(bus, device, function, &took);
    }
    dropped?;
    state.bindings.retain(|binding| binding.source != source);
    Ok(())
}

/// One line for a release that took longer than `SLOW_MS`.
fn say_slow(bus: u8, device: u8, function: u8, took: &Took) {
    let mut line = Line::new();
    line.str(b"[VT-D] release of ").dec(bus as u64).str(b":").dec(device as u64);
    line.str(b".").dec(function as u64).str(b" took ").dec(took.total());
    line.str(b" ms: state ").dec(took.lock_ms).str(b" ms, context ").dec(took.context_ms);
    line.str(b" ms, invalidation ").dec(took.invalidate_ms).str(b" ms").end();
}
