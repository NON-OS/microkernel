// NONOS Operating System (AGPL-3.0-or-later)
//! A short press of the power button, fixed or a control-method button's
//! Notify 0x80, in the power-only build every image ships: it reaches the
//! wiped power-off's press rule, and since that build runs no power-off of
//! its own the press goes to the shell as its Power key, which asks before
//! anything powers off. Nothing in that build asks AdminShutdown for it.

use crate::release::rule::{runs, Part};

const NOTIFY: &str = include_str!("../../capsule_acpi/src/buttons/notify.rs");
const BUTTON: &str = include_str!("../../capsule_acpi/src/power/off/button.rs");
const SERVE: &str = include_str!("../../capsule_acpi/src/power/off/serve.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn a_press_in_every_image_is_the_shells_power_key() {
    assert!(!runs(true, Part::PowerOff), "the power-only build runs no power-off of its own");
    assert!(runs(false, Part::PowerOff), "a full build does");
    let notify = flat(NOTIFY);
    assert!(
        notify.contains("STATUS_CHANGEifpower=>crate::power::off::press(&mutb.presses,now_ms()),")
    );
    assert!(flat(BUTTON).contains("Press::PowerOff=>power_off(Why::Button),"));
    let serve = flat(SERVE);
    let ask = &serve[serve.find("pubfnpower_off(").unwrap()..serve.find("fnsaid(").unwrap()];
    let gate = ask.find("if!crate::release::on(crate::release::Part::PowerOff){").unwrap();
    let key = ask.find("acpi_event(POWER_BUTTON,0)").unwrap();
    let asked = ask.find("ASKED.store(").unwrap();
    assert!(gate < key && key < asked, "off in the release, the press is the key, never asked");
    assert!(ask[gate..asked].contains("return"), "and the power-off is not asked");
}
