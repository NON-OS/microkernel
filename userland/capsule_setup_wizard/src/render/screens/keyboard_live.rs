/*
 * The layout is written to the policy store the moment the keyboard step
 * is confirmed, not at the end of setup: the name and the Wi-Fi passphrase
 * come later and are typed through the PS/2 and USB drivers, which follow
 * the store's layout. Written only at commit, a passphrase with symbols was
 * typed in the US layout and the join failed. The commit writes it again,
 * so a refusal here is still named on the review screen.
 */

/// Write `layout` through `set` when the person leaves the keyboard step
/// forward and there is a store to write to. `None` when nothing was
/// written, else the store's answer.
pub fn write_on_advance(
    advancing: bool,
    port: u32,
    layout: u8,
    set: impl FnOnce(u32, u8) -> Result<(), i32>,
) -> Option<Result<(), i32>> {
    if !advancing || port == 0 {
        return None;
    }
    Some(set(port, layout))
}

/// The line Setup says when the keyboard step was confirmed and the chosen
/// layout is not in the store, so the keys typed next still follow the
/// layout the keyboard drivers had; None when it was written or nothing was
/// confirmed.
pub fn unsaved_line(
    advancing: bool,
    written: Option<Result<(), i32>>,
) -> Option<alloc::string::String> {
    let why = match (advancing, written) {
        (false, _) | (true, Some(Ok(()))) => return None,
        (true, None) => alloc::string::String::from("no settings store was found"),
        (true, Some(Err(e))) => alloc::format!("the settings store refused it ({e})"),
    };
    Some(alloc::format!(
        "[SETUP] keyboard layout not saved: {why}; keys follow the layout the keyboard drivers had\n"
    ))
}
