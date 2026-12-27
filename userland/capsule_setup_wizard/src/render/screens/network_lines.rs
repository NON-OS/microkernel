//! The lines under the network list: the driver, the join, the selected row,
//! remembering, and the wired card.

use nonos_wifi_client::{join_text, DriverStage, SavedError};

use crate::network::{wired_present, NetState};
use crate::render::ink::Style;
use crate::render::screens::mode;
use crate::render::theme::{FG, HINT, REFUSED};
use crate::render::widgets::text::cat;
use crate::setup::machine::{no_wifi, NoWifi};
use crate::state::Context;

pub fn describe(ctx: &Context, say: &mut impl FnMut(&[u8], Style, u32)) {
    let n = &ctx.net;
    let mut line = [0u8; 96];
    if n.typing {
        say(b"8 to 63 characters.", Style::Hint, HINT);
    }
    say(driver_line(n, &mut line), Style::Hint, HINT);
    // No driver answering is not a wait: say what to do instead.
    if let Some(next) = n.driver.is_none().then(no_wifi).and_then(|c| no_driver(c).1) {
        say(next, Style::Hint, HINT);
    }
    if n.joining {
        say(b"Joining. This takes up to 30 seconds.", Style::Body, FG);
        return;
    }
    if let Some(code) = n.result.filter(|_| !n.typing) {
        let color = if code == 0 { FG } else { REFUSED };
        let (net, mut line) = (n.tried.ssid(), [0u8; 160]);
        let said = match code {
            0 => cat(&mut line, &[b"Joined ", net, b"."]),
            _ => cat(&mut line, &[net, b": ", join_text(code).as_bytes()]),
        };
        say(said, Style::Body, color);
    }
    say(b"Open and Enterprise (802.1X) networks cannot be joined.", Style::Hint, HINT);
    // While a passphrase is typed, R is a letter of it.
    if mode::keeps(ctx) && !n.typing {
        say(remember_line(n, &mut line), Style::Body, FG);
    }
    if wired_present() {
        say(
            b"A wired card is present: a plugged-in cable is used without asking.",
            Style::Hint,
            HINT,
        );
    }
}

fn driver_line<'a>(n: &NetState, line: &'a mut [u8; 96]) -> &'a [u8] {
    let Some(d) = n.driver else {
        return no_driver(no_wifi()).0;
    };
    let mut why = [0u8; 64];
    if let Some(why) = n.stop.and_then(|s| s.text(&mut why)) {
        return cat(line, &[d.label().as_bytes(), b": ", why]);
    }
    let tail: &[u8] = match n.stage {
        Some(DriverStage::Ready) if n.count == 0 => b": listening for networks",
        Some(DriverStage::Ready) => b": ready",
        Some(stage) => return cat(line, &[d.label().as_bytes(), b": ", stage.text().as_bytes()]),
        None => b": not answering",
    };
    cat(line, &[b"Wi-Fi card: ", d.label().as_bytes(), tail])
}

/// With no Wi-Fi driver answering: why, from what this boot chose, and what to
/// do next. Setup holds no device list (DeviceEnum), so where the boot chose
/// nothing it cannot name the chip as Settings does: either NONOS has no
/// driver for it, or the driver did not start.
pub fn no_driver(why: NoWifi) -> (&'static [u8], Option<&'static [u8]>) {
    match why {
        NoWifi::Profile => (b"This boot runs no network: the boot menu chose it.", None),
        NoWifi::SetupOff => (
            b"Kernel setup has Network off, so no network driver started.",
            Some(b"Restart, press K in the boot menu and set Network to Wired and Wi-Fi."),
        ),
        NoWifi::DmaOff => (
            b"DMA protection is off, so no network card may be claimed.",
            Some(b"Turn VT-d or AMD-Vi on in the firmware and restart."),
        ),
        NoWifi::WiredOnly => (
            b"Kernel setup has Network on Wired only, so no Wi-Fi driver started.",
            Some(b"Use Ethernet, or press K in the boot menu and set Network to Wired and Wi-Fi."),
        ),
        NoWifi::Driver => (
            b"No Wi-Fi driver is running: none for this chip yet, or it did not start.",
            Some(b"Use Ethernet or USB tethering; Settings names the chip."),
        ),
    }
}

fn remember_line<'a>(n: &NetState, line: &'a mut [u8; 96]) -> &'a [u8] {
    // An open network has no passphrase to save, and one joined before the
    // review last finished no longer has it here.
    if n.joined.is_some() && n.pass_len == 0 && !n.kept {
        return b"The network joined is for this boot only.";
    }
    match (n.remember, n.cannot_keep) {
        _ if n.kept => b"Remembered on this boot's disk, sealed with the TPM key",
        (true, _) => b"R: will be remembered on this boot's disk, sealed with the TPM key",
        (false, Some(e)) => cat(line, &[b"Cannot remember it: ", why_not(e)]),
        (false, None) => b"R: remember this network",
    }
}

/// Why a network cannot be remembered. The text of the error is ASCII, for
/// the log too.
pub fn why_not(e: SavedError) -> &'static [u8] {
    match e {
        SavedError::NoStore => b"No N\xD8NOS store on this boot's disk",
        e => e.text().as_bytes(),
    }
}
