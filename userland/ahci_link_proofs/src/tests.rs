// NONOS Operating System (AGPL-3.0-or-later)
//! The link predicates gate command issue. A command must not be issued until
//! the PHY reports DET==3 and the device has cleared BSY and DRQ; these pin the
//! exact bit decode against the SATA status and task-file registers.

use crate::engine::link::established::link_established;
use crate::engine::link::ready::device_ready;

#[test]
fn link_is_established_only_when_det_is_three() {
    assert!(link_established(0x3)); // present, PHY communication established
    assert!(link_established(0x0000_0113)); // upper SSTS fields ignored, DET==3
    assert!(!link_established(0x0)); // no device
    assert!(!link_established(0x1)); // present, no communication yet
    assert!(!link_established(0x4)); // PHY offline
}

#[test]
fn device_is_ready_only_when_bsy_and_drq_are_clear() {
    assert!(device_ready(0x00)); // idle
    assert!(device_ready(0x40)); // an unrelated status bit set, BSY/DRQ clear
    assert!(!device_ready(0x80)); // BSY set
    assert!(!device_ready(0x08)); // DRQ set
    assert!(!device_ready(0x88)); // both set
}

// The status a give-up leaves with: a controller with no disk on
// any port is a clean EXIT_EMPTY, every other give-up stays EXIT_GAVE_UP.
#[path = "../../capsule_driver_ahci/src/exit_code.rs"]
mod exit_code;

#[test]
fn a_controller_with_no_disk_leaves_empty_not_given_up() {
    use crate::error::AhciError;
    use exit_code::exit_code;
    use nonos_libc::bringup::{EXIT_ABSENT, EXIT_EMPTY, EXIT_GAVE_UP};
    assert_eq!(exit_code(EXIT_GAVE_UP, Some(AhciError::NoDisk)), EXIT_EMPTY);
    assert_eq!(exit_code(EXIT_GAVE_UP, Some(AhciError::Timeout)), EXIT_GAVE_UP, "a failing disk");
    assert_eq!(exit_code(EXIT_GAVE_UP, None), EXIT_GAVE_UP);
    assert_eq!(exit_code(EXIT_ABSENT, Some(AhciError::NoDisk)), EXIT_ABSENT, "no controller");
    assert_eq!((EXIT_EMPTY, EXIT_GAVE_UP), (3, 6));
}

#[test]
fn the_driver_leaves_with_the_code_its_last_attempt_gives() {
    let main = include_str!("../../capsule_driver_ahci/src/main.rs");
    assert!(main.contains("last = Some(e);"), "the last failure is not kept");
    assert!(main.contains("Err(code) => mk_exit(exit_code::exit_code(code, last)),"));
}

// The walk of an installed machine with an empty SATA controller: ports 0, 1
// and 3 to 5 read SSTS 0 with SIG 0xffff0101, port 2 SSTS 0x113 with an
// ATAPI drive (SIG 0xeb140101). Every port said it holds no disk, which no
// second walk changes, so the bring-up ends at the first.
#[test]
fn an_empty_controller_is_a_whole_answer_at_its_first_walk() {
    use crate::constants::regs::PORT_SCTL;
    use crate::engine::link::{is_ata_disk, link_up};
    use crate::error::{reason, AhciError};
    use crate::regs::Regs;
    let mut file = [0u32; 0x80 / 4];
    file[PORT_SCTL as usize / 4] = 0x300;
    let empty = link_up(Regs::new(file.as_mut_ptr() as u64), 0, 10_000);
    assert_eq!(empty, Err(AhciError::NoDisk), "SSTS 0 through the debounce");
    assert!(!is_ata_disk(0xeb14_0101), "the ATAPI drive on port 2 is no disk");
    assert!(exit_code::settled(reason(AhciError::NoDisk)));
}

// A disk still spinning up, or a link still negotiating, fails the walk with
// a timeout, which keeps the retries.
#[test]
fn a_port_still_coming_up_keeps_the_retries() {
    use crate::constants::regs::PORT_SSTS;
    use crate::engine::link::link_up;
    use crate::error::{reason, AhciError};
    use crate::regs::Regs;
    let mut file = [0u32; 0x80 / 4];
    file[PORT_SSTS as usize / 4] = 0x001;
    let late = link_up(Regs::new(file.as_mut_ptr() as u64), 0, 10_000);
    assert_eq!(late, Err(AhciError::Timeout), "a late link");
    for e in [AhciError::Timeout, AhciError::DeviceNotFound] {
        assert!(!exit_code::settled(reason(e)), "{e:?}");
    }
}

// A disk busy past the ready wait at bring-up: the walk fails with a
// timeout, and the next walk, which still finds it, is not skipped.
#[test]
fn a_disk_busy_past_the_ready_wait_is_walked_again() {
    use crate::engine::link::link_up;
    use crate::error::{reason, AhciError};
    use crate::model::{Outcome, Rig, Step};
    crate::clock::run_on_model_time(true);
    let rig = Rig::new(vec![Step { ms: 1, outcome: Outcome::Clean }], false);
    let spun_up = crate::clock::now() + std::time::Duration::from_millis(12_000);
    rig.hba().quirks.busy_until = Some(spun_up);
    let first = link_up(rig.regs(), rig.port.base, 10_000);
    let second = link_up(rig.regs(), rig.port.base, 10_000);
    crate::clock::run_on_model_time(false);
    assert_eq!(first, Err(AhciError::Timeout));
    assert!(!exit_code::settled(reason(AhciError::Timeout)));
    assert_eq!(second, Ok(()), "the second walk finds the disk spun up");
}

#[test]
fn the_driver_ends_its_bring_up_at_a_whole_answer() {
    let main = include_str!("../../capsule_driver_ahci/src/main.rs");
    assert!(main.contains("start_driver_until(DRIVER, present, attempt, exit_code::settled);"));
    let serve = include_str!("../../capsule_driver_ahci/src/setup/serve.rs");
    assert!(serve.contains("return Err(w.first_port_error.unwrap_or(AhciError::NoDisk));"));
}
