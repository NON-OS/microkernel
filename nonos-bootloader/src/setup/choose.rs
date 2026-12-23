// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Kernel setup in the boot: the machine as it is, the settings kept for it,
//! the screens when they are due, the save, and what the kernel is handed.
//! It runs after the kernel verified and before anything is handed over. A
//! machine nobody is at, and a save that fails, both go on to the kernel.

extern crate alloc;
use alloc::boxed::Box;
use uefi::prelude::*;

use super::early::{asked, dma_consent, loaded, raise, raised};
use super::facts::Facts;
use super::machine::{Entry, Machine, Values};
use super::model::{values_of, Model};
use super::saved::{Loaded, Settings};
use super::table::{Fact, CONTRAST, DMA, LARGE, MODES};
use crate::boot_entry::{look, write_look, EMULATION_CONSENT};
use crate::display::gop::{change, is_initialized};
use crate::display::look::{self as look_bits, set_look};
use crate::display::scenes::usable;
use crate::display::term::lines::any;
use crate::display::text::Text;
use crate::handoff::types::setup::{
    Choices, DEFAULTS, MODULE_KIND_SETUP, NETWORK, NETWORK_ON, POLICY, SETUP_LEN, STORAGE,
};
use crate::handoff::types::Module;
use crate::kernel_verify::CryptoVerifyResult;
use crate::loader::file::{boot_device, BootDevice};
use crate::log::logger::log_info;
use crate::menu::{BootIntent, SecurityMode};
use crate::security::{
    floor_kept, floor_state, tpm_present, PairState, SecurityContext, SecurityPolicy,
};

/// What this boot runs with.
pub struct Chosen {
    choices: Choices,
    pub hardened: bool,
    /// Whether devices may reach all memory where no IOMMU is used: the
    /// value on the screen, in the hand-off flag and in PCR 12 alike.
    pub dma: bool,
}

impl Chosen {
    /// The record as the kernel reads it.
    pub(super) fn record(&self) -> [u8; SETUP_LEN] {
        self.choices.encode()
    }

    /// The record as a module for the kernel, in loader memory it never
    /// gives its allocator.
    pub fn module(&self) -> Module {
        let record: &'static [u8; SETUP_LEN] = Box::leak(Box::new(self.record()));
        Module {
            base: record.as_ptr() as u64,
            size: SETUP_LEN as u64,
            kind: MODULE_KIND_SETUP,
            reserved: 0,
        }
    }
}

pub fn choose(
    st: &mut SystemTable<Boot>,
    sec: &SecurityContext,
    crypto: &CryptoVerifyResult,
    mode: SecurityMode,
    intent: BootIntent,
) -> Chosen {
    let loaded = loaded();
    let machine = machine(st, sec, mode, intent);
    let mut model = Model::new(machine, facts(st, sec, crypto, &loaded), start(st, &loaded));
    /* An emulator of a developer has no first boot worth stopping for. */
    let by_itself = !asked() && !loaded.decided() && !EMULATION_CONSENT;
    if (asked() || by_itself) && (usable() || any()) {
        let note = match loaded {
            Loaded::Refused { why, hardened: false } => why.words(),
            Loaded::Refused { why, hardened: true } => why.words_hardened(),
            _ => b"",
        };
        model.keeping = super::store::keeping(st.boot_services());
        if super::run::run(st, &mut model, by_itself, note) {
            if let Some(trouble) = save(st, &mut model) {
                super::run::tell(st, &model, trouble);
            }
        }
    }
    let values = model.effective();
    let choices = Model::record(&values);
    if choices.hardened() && mode == SecurityMode::Standard {
        raise();
    }
    if values[STORAGE] != model.values()[STORAGE] {
        log_info("setup", "an install writes to the disk you name: keeping nothing waits a start");
    }
    Chosen { choices, hardened: choices.hardened(), dma: values[DMA] == 1 }
}

/// The values setup opens with: what is kept, or the defaults.
fn start(st: &SystemTable<Boot>, loaded: &Loaded) -> Values {
    let mut choices = loaded.choices().unwrap_or(DEFAULTS);
    choices.set(POLICY, loaded.hardened() as u8);
    /* The lanes of a developer reach the network of the emulator, as their
     * loader gives the DMA consent itself. */
    if EMULATION_CONSENT && !loaded.decided() {
        choices.set(NETWORK, NETWORK_ON);
    }
    let rt = st.runtime_services();
    let bits = look(rt);
    let bit = |b: u8| (bits & b != 0) as u8;
    let beside = [dma_consent() as u8, bit(look_bits::LARGE), bit(look_bits::CONTRAST)];
    values_of(&choices, beside)
}

/// What did not hold, in words for the person.
fn save(st: &mut SystemTable<Boot>, model: &mut Model) -> Option<&'static [u8]> {
    let (was, now) = (*model.kept(), *model.values());
    let (bs, rt) = (st.boot_services(), st.runtime_services());
    let mut trouble: Option<&'static [u8]> = None;
    let choices = Model::record(&now);
    let settings = Settings { choices, dma: now[DMA] == 1, by_menu: false };
    match super::store::save(bs, rt, &settings) {
        Ok(true) => log_info("setup", "settings saved, sealed by the TPM"),
        Ok(false) => log_info("setup", "settings saved, not sealed: no TPM"),
        Err(why) => trouble = Some(why.words()),
    }
    /* The other bits of the look belong to the menu. */
    let bits = (look(rt) & !(look_bits::LARGE | look_bits::CONTRAST))
        | (look_bits::LARGE * now[LARGE])
        | (look_bits::CONTRAST * now[CONTRAST]);
    if [LARGE, CONTRAST].iter().any(|&s| now[s] != was[s]) {
        set_look(bits);
        if !write_look(rt, bits) {
            trouble = trouble.or(Some(b"The firmware did not keep the look of the screens"));
        }
    }
    model.saved();
    trouble
}

fn machine(
    st: &SystemTable<Boot>,
    sec: &SecurityContext,
    mode: SecurityMode,
    intent: BootIntent,
) -> Machine {
    let bs = st.boot_services();
    let native = change::native();
    let mut modes = change::offers(bs, MODES);
    for (offered, size) in modes.iter_mut().zip(MODES).skip(1) {
        *offered &= size != native;
    }
    modes[0] = is_initialized();
    Machine {
        hardened_build: SecurityPolicy::from_build() == SecurityPolicy::Hardened,
        entry: match mode {
            SecurityMode::Hardened if !loaded().hardened() => Entry::Hardened,
            SecurityMode::Hardened | SecurityMode::Standard | SecurityMode::Development => {
                Entry::Standard
            }
            SecurityMode::SafeMode => Entry::Safe,
            SecurityMode::NetworkIsolated => Entry::AirGapped,
            SecurityMode::Recovery => Entry::Recovery,
        },
        raised: raised(),
        installing: intent == BootIntent::Install,
        emulation: EMULATION_CONSENT,
        meets_hardened: sec.secure_boot_enabled
            && sec.platform_key_present
            && sec.signature_database_valid
            && sec.measured_boot_active,
        floor: floor_kept(bs),
        iommu: super::iommu::listed(crate::handoff::get_acpi_rsdp(st)),
        from_usb: boot_device(bs) == BootDevice::UsbStick,
        starts_cores: cfg!(target_arch = "x86_64"),
        modes,
        native,
    }
}

/// The rollback floor as the TPM has it now, read and never written.
fn floor(st: &SystemTable<Boot>) -> Text {
    let bs = st.boot_services();
    if !tpm_present(bs) {
        return Text::new().push(b"No TPM to keep it");
    }
    match floor_state(bs).map(PairState::words) {
        Some((words, Some(floor))) => Text::new().push(words).dec(floor),
        Some((words, None)) => Text::new().push(words),
        None => Text::new().push(b"No release key to keep it under"),
    }
}

fn facts(
    st: &SystemTable<Boot>,
    sec: &SecurityContext,
    crypto: &CryptoVerifyResult,
    loaded: &Loaded,
) -> Facts {
    let word = |s: &[u8]| Text::new().push(s);
    let pick = |yes: bool, a: &[u8], b: &[u8]| word(if yes { a } else { b });
    let tpm: &[u8] = match (sec.measured_boot_active, tpm_present(st.boot_services())) {
        (true, _) => b"Present",
        (false, true) => b"Present, not measuring",
        (false, false) => b"Not found",
    };
    let saved = match loaded {
        Loaded::None if super::store::notices(st.boot_services()) => word(b"None yet"),
        Loaded::None => word(b"None found"),
        Loaded::Kept { sealed: true, .. } => word(b"Sealed to this machine"),
        Loaded::Kept { sealed: false, .. } => word(b"Not sealed: no TPM"),
        Loaded::Refused { why, .. } => word(why.words()),
    };
    Facts::empty()
        .checked(crypto.signature_valid, crypto.kernel_attested())
        .with(Fact::SelfAttestation, word(b"On"))
        .with(Fact::RollbackFloor, floor(st))
        .with(Fact::ReleaseKeys, pick(sec.key_count > 0, b"Ed25519, ML-DSA-65", b"None"))
        .with(Fact::SecureBoot, pick(sec.secure_boot_enabled, b"On", b"Off"))
        .with(Fact::Tpm, word(tpm))
        .with(Fact::HardwareRng, pick(sec.hardware_rng_available, b"Present", b"Not found"))
        .with(Fact::Signature, pick(crypto.signature_valid, b"Valid", b"Not signed"))
        .with(Fact::KernelProof, pick(crypto.kernel_attested(), b"Valid", b"Not valid"))
        .with(Fact::KernelRoot, Text::new().hex(&crypto.attest_policy().kernel_root[..8]))
        .with(Fact::SavedSettings, saved)
}
