// NONOS Operating System (AGPL-3.0-or-later)
//! A start of MTP that ran out of time is told by what its CPU and the power
//! states said, and no two of these ends share a code.

use std::collections::BTreeSet;

use crate::apple::asc_cpu::{Words, CPU_RUN};
use crate::apple::mtp_bring_up::BringUpError;
use crate::apple::mtp_state::{Off, Reached};
use crate::apple::mtp_state_words::{words, WORDS_MAX};
use crate::apple::mtp_why::{attach, domain, Stood};
use crate::apple::rtkit::{Message, Mgmt};
use crate::apple::rtkit_boot::{Fault, Phase};
use crate::apple::rtkit_session::SessionError;
use crate::dart::was::Was;
use crate::memory::iommu::IommuError;

const fn cpu(control: u32, status: u32) -> Words {
    Words { control, status }
}

/// Halted as it was found, started, and running when given up.
const RAN: Stood =
    Stood { phase: Phase::Hello, iop: 0, ap: 0, found: cpu(0, 1), left: cpu(CPU_RUN, 0) };

fn late(s: Stood) -> Off {
    s.why(Off::Timeout)
}

#[test]
fn a_start_without_a_hello_is_told_by_its_cpu() {
    assert_eq!(late(RAN), Off::Timeout, "it runs and is silent");
    assert_eq!(late(Stood { left: cpu(0, 1), ..RAN }), Off::NotRun);
    for idle in [1, 2, 3] {
        assert_eq!(late(Stood { left: cpu(CPU_RUN, idle), ..RAN }), Off::Idle);
    }
    assert_eq!(late(Stood { left: cpu(CPU_RUN, 4), ..RAN }), Off::Timeout, "no idle bit");
    assert_eq!(late(Stood { found: cpu(CPU_RUN, 0), ..RAN }), Off::Asleep);
    assert_eq!(late(Stood { left: cpu(u32::MAX, u32::MAX), ..RAN }), Off::NothingThere);
}

#[test]
fn past_the_hello_only_the_power_states_count() {
    let stood = |phase, iop, ap| Stood { phase, iop, ap, left: cpu(CPU_RUN, 1), ..RAN };
    assert_eq!(late(stood(Phase::EpMap, 0, 0)), Off::Timeout);
    assert_eq!(late(stood(Phase::Power, 0, 0)), Off::Timeout);
    assert_eq!(late(stood(Phase::Power, 0x10, 0)), Off::IopPower);
    assert_eq!(late(stood(Phase::ApPower, 0x20, 0)), Off::ApSilent);
    assert_eq!(late(stood(Phase::ApPower, 0x20, 0x220)), Off::ApPower);
    assert_eq!(late(stood(Phase::Running, 0x10, 0x20)), Off::IopPower);
}

#[test]
fn an_end_that_is_not_time_stays_what_it_is() {
    let halted = Stood { left: cpu(0, 1), ..RAN };
    for off in [Off::Crashed, Off::Buffer, Off::Refused, Off::Version, Off::Early] {
        assert_eq!(halted.why(off), off);
    }
}

#[test]
fn a_version_and_an_early_message_are_no_plain_refusal() {
    let off = |e| Off::from(BringUpError::Session(e));
    assert_eq!(off(SessionError::Boot(Fault::Version { min: 13, max: 14 })), Off::Version);
    assert_eq!(off(SessionError::Early(Message { endpoint: 0x20, payload: 1 })), Off::Early);
    let odd = Fault::Unexpected(Phase::Hello, Mgmt::Other(3));
    assert_eq!(off(SessionError::Boot(odd)), Off::Refused);
}

#[test]
fn each_of_these_ends_has_a_code_of_its_own() {
    use Reached::*;
    let ends = [
        (Nothing, Off::Attach),
        (Nothing, Off::NoUnit),
        (Nothing, Off::Locked),
        (Nothing, Off::NoStream),
        (Nothing, Off::Unit),
        (Started, Off::NothingThere),
        (Started, Off::Timeout),
        (Hello, Off::Timeout),
        (Endpoints, Off::Timeout),
        (Started, Off::NotRun),
        (Started, Off::Idle),
        (Started, Off::Asleep),
        (Endpoints, Off::IopPower),
        (Endpoints, Off::ApSilent),
        (Endpoints, Off::ApPower),
        (Hello, Off::Refused),
        (Started, Off::Version),
        (Hello, Off::Early),
        (Hello, Off::Crashed),
        (Enabled, Off::Crashed),
    ];
    let said = ends.map(|(reached, off)| words(reached, Some(off)).unwrap());
    let code = |s: &'static str| s.rsplit_once(" (").unwrap().1;
    assert_eq!(said.into_iter().map(code).collect::<BTreeSet<_>>().len(), ends.len());
    for s in said {
        assert!(s.len() <= WORDS_MAX && s.starts_with("built-in: "), "{s}");
    }
}

#[test]
fn a_stream_that_would_not_attach_is_told_by_its_dart() {
    assert_eq!(attach(IommuError::NoIommu, None), Off::NoUnit);
    for e in [IommuError::NoIommu, IommuError::BackendFault] {
        assert_eq!(attach(e, Some(Was::Locked)), Off::Locked);
        assert_ne!(attach(e, Some(Was::Translating)), Off::Locked);
    }
    assert_eq!(attach(IommuError::NotInitialized, None), Off::NoUnit);
    assert_eq!(attach(IommuError::InvalidDevice, None), Off::NoStream);
    assert_eq!(attach(IommuError::BackendFault, None), Off::Unit);
    for e in [IommuError::DeviceAttachFailed, IommuError::PageTableExhausted] {
        assert_eq!(attach(e, None), Off::Attach);
    }
}

#[test]
fn no_domain_is_told_by_the_dart_where_that_is_why() {
    for e in [IommuError::NoIommu, IommuError::NotInitialized] {
        assert_eq!(domain(e, None), Off::NoUnit);
        assert_eq!(domain(e, Some(Was::Locked)), Off::Locked);
    }
    for e in [IommuError::DomainExhausted, IommuError::BackendFault] {
        assert_eq!(domain(e, None), Off::NoDomain);
    }
    const DRIVER: &str = include_str!("../../../src/arch/aarch64/apple/mtp/driver.rs");
    assert!(DRIVER.contains("mtp_why::domain(e, was_left(info.dart, info.stream))"));
}
