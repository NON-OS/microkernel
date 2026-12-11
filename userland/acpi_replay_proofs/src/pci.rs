// NONOS Operating System (AGPL-3.0-or-later)
//! Real machines' PCI functions through the device matcher of the kernel: each
//! function class, subclass, interface and ids to classify_family, and
//! the family to family_driver. A function no driver claims is named by
//! why: the classifier knows no family for it, or the family has no driver.
//! This says which driver the kernel would start for the ids; whether that
//! driver then serves the part is tier 3 to show.

use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use crate::corpus::CorpusError;
use crate::hardware::inventory::{classify_family, family_driver, HardwareFamily};
use crate::outcome::Outcome;

pub struct Function {
    pub report: String,
    pub hwid: String,
    pub address: String,
    pub class: u8,
    pub subclass: u8,
    pub progif: u8,
    pub vendor: u16,
    pub device: u16,
}

pub fn read(path: &Path) -> Result<Vec<Function>, CorpusError> {
    let text = fs::read_to_string(path).map_err(|_| CorpusError::NoManifest(path.to_path_buf()))?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let bad = || CorpusError::BadLine(i + 1);
        let [report, hwid, address, class, sub, progif, vendor, device] = c[..] else { return Err(bad()) };
        let byte = |s: &str| u8::from_str_radix(s, 16).map_err(|_| bad());
        let word = |s: &str| u16::from_str_radix(s, 16).map_err(|_| bad());
        out.push(Function {
            report: report.to_string(),
            hwid: hwid.to_string(),
            address: address.to_string(),
            class: byte(class)?,
            subclass: byte(sub)?,
            progif: byte(progif)?,
            vendor: word(vendor)?,
            device: word(device)?,
        });
    }
    Ok(out)
}

pub fn matched(f: &Function) -> Outcome {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let family = classify_family(f.class, f.subclass, f.progif, f.vendor, f.device);
        (family, family_driver(family))
    }));
    match r {
        Err(_) => Outcome::Panicked("the matcher panicked".to_string()),
        Ok((HardwareFamily::Unknown, _)) => Outcome::Refused("no-family"),
        Ok((_, None)) => Outcome::Refused("family-without-driver"),
        Ok((family, Some(driver))) => Outcome::Taken(format!("{family:?} {driver}")),
    }
}
