//! Exercise the firmware menu redraw after a selection or countdown change.

pub use super::nav::Nav;
use super::{default_entry, entries, keys, render, state};
use crate::loader::file::BootDevice;
use crate::security::SecurityContext;

/// Draw the initial menu and update the selected row and countdown in place.
pub fn paint_updates(sec: &SecurityContext, selected: usize, seconds: u32) {
    let mut frame = state::Frame::new(default_entry(), 10, sec, BootDevice::UsbStick, false);
    frame.intro = false;
    render::render(&frame, state::Dirty::All);
    frame.sel = selected;
    render::render(&frame, state::Dirty::Selection);
    frame.remaining_s = seconds;
    render::render(&frame, state::Dirty::Timer);
}

/// Draw the first menu frame with the current accessibility preferences.
pub fn paint_initial(sec: &SecurityContext) {
    let frame = state::Frame::new(default_entry(), 10, sec, BootDevice::UsbStick, false);
    render::render(&frame, state::Dirty::All);
}

/// Apply one decoded key. Return the new row and whether it activates an entry.
/// An initial row outside the menu has no valid transition.
pub fn navigate(selected: usize, key: Nav) -> Option<(usize, bool)> {
    entries::ENTRIES.get(selected)?;
    let mut next = selected;
    let activated = keys::apply(key, &mut next).is_some();
    Some((next, activated))
}
