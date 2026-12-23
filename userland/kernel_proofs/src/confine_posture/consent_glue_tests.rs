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

//! The consent to the no-IOMMU posture is that of the person, given at the boot
//! menu, and nothing a running system does can give it (NKA-2026-030): the
//! loader keeps it in a firmware variable readable and writable only while
//! boot services run, sets DMA_CONSENT from that alone, and a development
//! emulation build (dev-qemu, never sealed for release) is the only one that
//! gives it without the menu.

const VARS: &str = include_str!("../../../../nonos-bootloader/src/boot_entry/vars.rs");
const FLAGS: &str = include_str!("../../../../nonos-bootloader/src/handoff/prepare/flags.rs");
const GATHER: &str = include_str!("../../../../nonos-bootloader/src/handoff/exit/gather.rs");
const KEPT: &str = include_str!("../../../../nonos-bootloader/src/boot_entry/kept.rs");
const MENU: &str = include_str!("../../../../nonos-bootloader/src/bootmenu/run.rs");
const LOADER: &str = include_str!("../../../../nonos-bootloader/Cargo.toml");
const CONFIG: &str = include_str!("../../../../tools/nix/config.nix");

fn body<'a>(text: &'a str, start: &str) -> &'a str {
    let at = text.find(start).unwrap_or_else(|| panic!("{start}"));
    &text[at..at + text[at..].find("\n}\n").expect("its end")]
}

#[test]
fn the_setting_lives_only_while_boot_services_run() {
    let write = body(VARS, "pub fn write_dma_consent(");
    assert!(write.contains("keep(rt, DMA_CONSENT, &[allowed as u8])"));
    /* NV | BS, exactly: a running system could grant itself the posture. */
    assert!(KEPT.contains("pub const KEPT: u32 = 0x1 | 0x2;"));
    assert!(VARS.contains("VariableAttributes::from_bits_retain(kept::KEPT)"));
    let get = body(KEPT, "pub fn taken(");
    assert!(get.contains("== KEPT"), "one with other attributes is not taken");
}

#[test]
fn only_the_exact_value_one_or_an_emulation_build_consents() {
    let read = body(VARS, "pub fn dma_consent(");
    assert!(
        read.contains("EMULATION_CONSENT || kept(rt, DMA_CONSENT).as_deref() == Some(&[1u8][..])")
    );
    assert!(VARS.contains("pub const EMULATION_CONSENT: bool = cfg!(feature = \"dev-qemu\");"));
}

#[test]
fn the_flag_comes_from_the_setting_alone() {
    assert!(body(FLAGS, "pub fn build_handoff_flags(")
        .contains("if dma_consent {\n        f |= flags::DMA_CONSENT;\n    }"));
    assert!(
        GATHER.contains("let dma_consent = crate::boot_entry::dma_consent(st.runtime_services());")
    );
    assert_eq!(GATHER.matches("dma_consent,").count(), 1);
}

#[test]
fn the_menu_switches_it_and_shows_what_the_firmware_kept() {
    let pick = &MENU[MENU.find("Some(Pick::DeviceMemory) => {").expect("the switch")..];
    let pick = &pick[..pick.find("None => {}").expect("its end")];
    assert!(pick.contains("write_dma_consent(rt, !f.dma_consent)"));
    assert!(pick.contains("f.dma_consent = dma_consent(rt);"), "read back, not assumed");
}

#[test]
fn no_release_loader_consents_without_the_menu() {
    // standard-qemu seals the qemu profile with nonos-release: it no longer
    // consents by build, so only dev-qemu, which nothing seals, does.
    assert!(!VARS.contains("feature = \"standard-qemu\""));
    assert!(CONFIG.contains("++ lib.optional (loader != \"dev-qemu\") \"nonos-release\";"));
    assert!(LOADER.contains("\nstandard-qemu = [\"standard\"]\n"), "no dev-qemu inside");
    assert!(LOADER.contains("\nproduction = [\"hardened\"]\n"));
    assert_eq!(LOADER.matches("\"dev-qemu\"").count(), 0, "no feature turns dev-qemu on");
}
