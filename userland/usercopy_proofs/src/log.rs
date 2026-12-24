// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's `warn!`, which here only forms its line.

#[macro_export]
macro_rules! log_warn {
    ($($t:tt)*) => {{
        let _ = format_args!($($t)*);
    }};
}

pub use crate::log_warn as warn;
