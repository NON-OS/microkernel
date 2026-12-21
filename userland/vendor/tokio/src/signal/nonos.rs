//! Ctrl-C on NONOS. The Terminal owns Ctrl-C and ends the program in the
//! foreground itself, so no interrupt is delivered to the program and a wait
//! for one never ends, as the NONOS port of the ctrlc crate waits
//! (`userland/upstream-src/ctrlc-3.5.2/src/platform/nonos.rs`).

use super::RxFuture;
use crate::sync::watch;

use std::io;
use std::sync::OnceLock;

/// A sender that never sends, kept for the life of the program: a receiver
/// of it waits for a change that never comes, and never sees it dropped.
static SILENT: OnceLock<watch::Sender<()>> = OnceLock::new();

pub(super) fn ctrl_c() -> io::Result<RxFuture> {
    let silent = SILENT.get_or_init(|| watch::channel(()).0);
    Ok(RxFuture::new(silent.subscribe()))
}
