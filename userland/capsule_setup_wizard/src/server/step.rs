pub use nonos_app_skeleton::{KEY_DOWN, KEY_UP};
use nonos_app_skeleton::{KEY_END, KEY_HOME};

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

/// Moving through a list: the arrows, Home and End, j and k, or a digit.
pub fn list_nav(sel: &mut u8, len: u8, code: u32) -> Option<Outcome> {
    match code {
        KEY_UP | 0x6B => {
            *sel = sel.saturating_sub(1);
            Some(Outcome::Stay)
        }
        KEY_DOWN | 0x6A => {
            if *sel + 1 < len {
                *sel += 1;
            }
            Some(Outcome::Stay)
        }
        KEY_HOME => {
            *sel = 0;
            Some(Outcome::Stay)
        }
        KEY_END => {
            *sel = len.saturating_sub(1);
            Some(Outcome::Stay)
        }
        0x31..=0x39 => {
            let i = (code - 0x31) as u8;
            if i < len {
                *sel = i;
            }
            Some(Outcome::Stay)
        }
        _ => None,
    }
}
