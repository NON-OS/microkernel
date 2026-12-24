// NONOS Operating System (AGPL-3.0-or-later)
//! The serve point of `src/smp/serve.rs`: where another CPU's unmap may land
//! while a copy runs. The model runs the hook a test set there.

/// As `src/smp/serve.rs` has it (a test reads it there).
pub const SERVE_UNIT: usize = 64 * 1024;

pub fn serve_shootdowns() {
    crate::model::serve();
}
