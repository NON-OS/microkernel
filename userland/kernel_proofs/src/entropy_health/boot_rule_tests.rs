// NONOS Operating System (AGPL-3.0-or-later)
//! The entropy rule of the boot over every case (docs/hardware/failures.md
//! HW-T1-001): each source in its order, the TPM asked only when the two
//! before it are missing, and a refusal when none answers.

use std::cell::Cell;

use super::boot_rule::{decide, NoSource, Seeded};

#[test]
fn every_case_of_the_three_sources() {
    for cpu in [false, true] {
        for firmware in [false, true] {
            for tpm in [false, true] {
                let asked = Cell::new(false);
                let got = decide(cpu, firmware, || {
                    asked.set(true);
                    tpm
                });
                let want = if cpu {
                    Ok(Seeded::Cpu)
                } else if firmware {
                    Ok(Seeded::Firmware)
                } else if tpm {
                    Ok(Seeded::Tpm)
                } else {
                    Err(NoSource)
                };
                assert_eq!(got, want, "cpu {cpu} firmware {firmware} tpm {tpm}");
                assert_eq!(asked.get(), !cpu && !firmware, "the TPM is asked only as the last source");
            }
        }
    }
}

#[test]
fn the_cpu_path() {
    assert_eq!(decide(true, false, || false), Ok(Seeded::Cpu));
}

#[test]
fn the_firmware_path() {
    assert_eq!(decide(false, true, || false), Ok(Seeded::Firmware));
}

#[test]
fn the_tpm_path() {
    assert_eq!(decide(false, false, || true), Ok(Seeded::Tpm));
}

#[test]
fn no_source_refuses_the_boot() {
    assert_eq!(decide(false, false, || false), Err(NoSource));
}
