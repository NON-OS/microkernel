// NONOS Operating System (AGPL-3.0-or-later)

pub mod timer;

pub use timer::{get_tsc_frequency, ns_to_tsc, tsc_to_ns};
