// NONOS Operating System (AGPL-3.0-or-later)
//! The FADT preferred power management profile: each number firmware may
//! write names its profile, anything past 8 is unspecified, and the server
//! and mobile groupings hold exactly their profiles.

use crate::arch::x86_64::acpi::tables::fadt::profile::PmProfile;

#[test]
fn each_number_names_its_profile_and_the_rest_are_unspecified() {
    for v in 0..=255u8 {
        assert_eq!(PmProfile::from_u8(v) as u8, if v <= 8 { v } else { 0 }, "{v}");
    }
}

#[test]
fn the_server_and_mobile_groupings_hold_exactly_their_profiles() {
    let servers: [u8; 3] = [4, 5, 7];
    let mobiles: [u8; 2] = [2, 8];
    for v in 0..=8u8 {
        let p = PmProfile::from_u8(v);
        assert_eq!(p.is_server(), servers.contains(&v), "{p:?}");
        assert_eq!(p.is_mobile(), mobiles.contains(&v), "{p:?}");
    }
}
