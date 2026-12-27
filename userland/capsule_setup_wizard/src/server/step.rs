pub use nonos_app_skeleton::{KEY_DOWN, KEY_UP};
use nonos_app_skeleton::{KEY_END, KEY_HOME};

#[path = "list_nav.rs"]
mod list_nav;
#[path = "navigation.rs"]
mod navigation;
pub use navigation::Navigation;

pub const K_ENTER: u32 = 0x0D;
pub const K_ENTER_LF: u32 = 0x0A;
pub const K_ESC: u32 = 0x1B;

pub enum Outcome {
    Advance,
    Back,
    Stay,
    /// Begin an edit through a numbered review line.
    Edit(u32),
    /// Choose the mode before asking for a desktop passphrase.
    DeferLock,
}

pub fn default_key(code: u32) -> Outcome {
    match code {
        K_ENTER | K_ENTER_LF => Outcome::Advance,
        K_ESC => Outcome::Back,
        _ => Outcome::Stay,
    }
}

/// Interpret a review key without applying any of the answers.
pub fn review_key(code: u32) -> Outcome {
    if super::order::review_target(code).is_some() {
        Outcome::Edit(code)
    } else {
        default_key(code)
    }
}

/// Moving through a list: the arrows, Home and End, j and k, or a digit
/// (list_nav.rs).
pub fn list_nav(sel: &mut u8, len: u8, code: u32) -> Option<Outcome> {
    list_nav::moved(sel, len, code).then_some(Outcome::Stay)
}
