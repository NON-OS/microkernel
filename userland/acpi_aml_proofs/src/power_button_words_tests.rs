// NONOS Operating System (AGPL-3.0-or-later)
//! What the boot says the power button will do: one plain line for each
//! case, saying what is missing and, where the button is not NONOS's to
//! read, what to use instead.

#[path = "../../../src/arch/x86_64/acpi/power_button/words.rs"]
mod words;

use crate::arch::x86_64::acpi::hw::power_button::Button;
use words::*;

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

#[test]
fn each_case_has_its_own_line_and_says_what_is_missing() {
    let all = [NO_FADT, ACPI_OFF, POLLED, POLLED_OFF, AML, REDUCED, NOT_PORT];
    for (i, a) in all.iter().enumerate() {
        assert!(text(a).starts_with("[ACPI] power button: "), "{}", text(a));
        assert!(all[i + 1..].iter().all(|b| b != a), "{}", text(a));
    }
    assert!(text(NO_FADT).contains("(FADT) is missing"));
    assert!(text(ACPI_OFF).contains("(ACPI mode off)"));
}

#[test]
fn a_button_nonos_cannot_read_points_to_power_off() {
    for b in [Button::ControlMethod, Button::HwReduced, Button::Unreachable] {
        assert!(text(said(&b)).contains("use Power Off in the desktop's menu"), "{b:?}");
    }
    assert_eq!(said(&Button::Fixed { sts_a: 0x400, sts_b: 0 }), POLLED);
}

#[test]
fn a_polled_button_says_what_a_press_does() {
    assert!(text(POLLED).contains("a press goes to the desktop"));
    assert!(text(POLLED_OFF).contains("a press powers off"));
}

#[test]
fn no_power_button_line_leans_on_a_register_or_device_id() {
    for line in [NO_FADT, ACPI_OFF, POLLED, POLLED_OFF, AML, REDUCED, NOT_PORT] {
        for word in ["SCI_EN", "PNP0C0C", "AML", "fixed feature", "polled", "I/O port"] {
            assert!(!text(line).contains(word), "{}: {word}", text(line));
        }
    }
}
