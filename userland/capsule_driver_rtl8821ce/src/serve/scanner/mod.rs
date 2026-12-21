// NONOS Operating System (AGPL-3.0-or-later)

//! The scan: the channels it visits, hopping between them, and draining
//! what each one heard.

mod channels;
mod drain;
mod hop;
mod state;

pub(super) use channels::{SCAN_CHANNELS, SCAN_FRAME_MAX};
pub(super) use state::Scanner;
