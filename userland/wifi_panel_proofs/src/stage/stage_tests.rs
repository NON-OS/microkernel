// NONOS Operating System (AGPL-3.0-or-later)
//! W4: stage 9 is iwlwifi restarting its firmware; 10 and 11 the MediaTek
//! driver's firmware package, missing or not matching; 12 the RTL8852BE's
//! radio set-up the chip did not finish; every code reads as
//! one stage, and a code past the last reads as unknown, never as ready.

use super::stage_kind::DriverStage;

#[test]
fn a_restart_reads_as_restarting_and_no_code_reads_as_another() {
    assert!(DriverStage::from_code(9) == DriverStage::Restarting);
    assert_eq!(DriverStage::Restarting.text(), "The card's firmware stopped; restarting it");
    let named: Vec<DriverStage> = (0..=12).map(DriverStage::from_code).collect();
    for (i, a) in named.iter().enumerate() {
        assert!(*a != DriverStage::Unknown, "code {i} is named");
        assert!(named[i + 1..].iter().all(|b| b != a), "code {i} is its own stage");
    }
    for code in 13..=u8::MAX {
        assert!(DriverStage::from_code(code) == DriverStage::Unknown, "code {code}");
    }
    assert!(DriverStage::from_code(0) == DriverStage::Ready);
    assert!(DriverStage::from_code(12) == DriverStage::ChipInit);
    assert_eq!(DriverStage::ChipInit.text(), "The card did not finish setting up its radio");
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
