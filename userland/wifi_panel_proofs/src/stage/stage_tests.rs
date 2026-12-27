// NONOS Operating System (AGPL-3.0-or-later)
//! W4: stage 9 is iwlwifi restarting its firmware; 10 and 11 the MediaTek
//! driver's firmware package, missing or not matching; 12 the RTL8852BE's
//! radio set-up the chip did not finish; 13 iwlwifi's firmware restarts
//! spent, the radio down for good; every code reads as
//! one stage, and a code past the last reads as unknown, never as ready.

use super::stage_kind::DriverStage;

#[test]
fn a_restart_reads_as_restarting_and_no_code_reads_as_another() {
    assert!(DriverStage::from_code(9) == DriverStage::Restarting);
    assert_eq!(DriverStage::Restarting.text(), "The card's firmware stopped; restarting it");
    let named: Vec<DriverStage> = (0..=13).map(DriverStage::from_code).collect();
    for (i, a) in named.iter().enumerate() {
        assert!(*a != DriverStage::Unknown, "code {i} is named");
        assert!(named[i + 1..].iter().all(|b| b != a), "code {i} is its own stage");
    }
    for code in 14..=u8::MAX {
        assert!(DriverStage::from_code(code) == DriverStage::Unknown, "code {code}");
    }
    assert!(DriverStage::from_code(0) == DriverStage::Ready);
    assert!(DriverStage::from_code(12) == DriverStage::ChipInit);
    assert_eq!(DriverStage::ChipInit.text(), "The card did not finish setting up its radio");
}

/// A card whose firmware keeps stopping is not said to have failed to load:
/// it loaded, and NONOS restarts it after a growing rest without end, so the
/// driver reports it restarting, never given up. The client still reads the
/// given-up code a driver may send.
#[test]
fn a_firmware_that_keeps_stopping_is_reported_restarting() {
    assert!(DriverStage::from_code(13) == DriverStage::GaveUp);
    assert_eq!(
        DriverStage::GaveUp.text(),
        "The card's firmware kept stopping; restart the computer"
    );
    let view = include_str!("../../../capsule_driver_iwlwifi/src/server/radio/view.rs");
    assert!(view.contains("const STAGE_RESTARTING: u8 = 9;"));
    assert!(view.contains("State::Restarting(r) => (STAGE_RESTARTING, r.restarts.tries(), 0),"));
    assert!(!view.contains("STAGE_GAVE_UP"), "the driver no longer gives up");
    let wait = include_str!("../../../capsule_driver_iwlwifi/src/server/radio/restart_wait.rs");
    assert!(wait.contains("self.state = State::Restarting(r);"));
    assert!(!wait.contains("State::Down("), "restarts are not a bring-up failure");
}

#[test]
fn the_firmware_package_stages_say_what_is_wrong_with_it() {
    assert!(DriverStage::from_code(10) == DriverStage::PackageMissing);
    assert!(DriverStage::from_code(11) == DriverStage::PackageMismatch);
    assert_eq!(
        DriverStage::PackageMissing.text(),
        "The firmware package is missing from the boot medium"
    );
    assert_eq!(
        DriverStage::PackageMismatch.text(),
        "The firmware package does not match this build"
    );
}

#[test]
fn a_card_with_no_air_path_points_at_what_works_on_this_build() {
    assert!(DriverStage::from_code(8) == DriverStage::NoAirPath);
    assert_eq!(
        DriverStage::NoAirPath.text(),
        "This card is not supported; use Ethernet or USB tethering"
    );
}

#[test]
fn no_stage_promises_later_or_points_at_a_driver_this_build_lacks() {
    for code in 0..=u8::MAX {
        let text = DriverStage::from_code(code).text();
        assert!(!text.contains("yet"), "code {code}: {text}");
        assert!(!text.contains("USB Wi-Fi"), "code {code}: {text}");
        assert!(text.len() <= 72, "code {code} is cut in a Settings row");
    }
}
