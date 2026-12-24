// NONOS Operating System (AGPL-3.0-or-later)

//! What is said while vfs refuses a record the restore needs: one line
//! when it starts, not one every pass, and the kept settings go on
//! answering "not ready" (awaits.rs), so Settings shows them as waiting
//! rather than as the defaults.

use core::sync::atomic::{AtomicBool, Ordering};

use nonos_libc::slice::bytes::debug_line;

use super::super::stage::Stage;

static SAID: AtomicBool = AtomicBool::new(false);

/// vfs refused the read `stage` makes: said once, and asked again.
pub(super) fn refused(stage: Stage) {
    if SAID.swap(true, Ordering::Relaxed) {
        return;
    }
    let line: &[u8] = match stage {
        Stage::Marker => {
            b"[POLICY] vfs refused the setup marker: asking again; kept settings wait\n"
        }
        Stage::Answers => {
            b"[POLICY] vfs refused the setup answers: asking again; kept settings wait\n"
        }
        _ => b"[POLICY] vfs refused the kept settings: asking again; kept settings wait\n",
    };
    let _ = debug_line(line);
}
