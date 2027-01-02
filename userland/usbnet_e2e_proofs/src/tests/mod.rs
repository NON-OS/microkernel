// NONOS Operating System (AGPL-3.0-or-later)
//! Each proof once for every adapter.

mod bind;
mod boot;
mod cable;
mod idle;
mod lease;
mod torn;
mod two;
mod unplug;

/// A test named `$name` in a module named as each adapter.
macro_rules! each_adapter {
    ($($name:ident),+ $(,)?) => {
        each_adapter!(@ rtl8153 $($name)+);
        each_adapter!(@ ax88179 $($name)+);
        each_adapter!(@ ncm $($name)+);
        each_adapter!(@ ecm $($name)+);
        each_adapter!(@ rndis $($name)+);
    };
    (@ $kind:ident $($name:ident)+) => {
        mod $kind {
            $(#[test]
            fn $name() {
                super::$name(stringify!($kind));
            })+
        }
    };
}
pub(crate) use each_adapter;
