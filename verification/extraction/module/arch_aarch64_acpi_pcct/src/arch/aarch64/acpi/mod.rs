// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/aarch64/acpi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/aarch64/acpi/le.rs"]
pub mod le;

#[path = "../../../../../../../../src/arch/aarch64/acpi/pcct.rs"]
pub mod pcct;

#[path = "../../../../../../../../src/arch/aarch64/acpi/pcct_extended.rs"]
pub mod pcct_extended;

#[path = "../../../../../../../../src/arch/aarch64/acpi/pcct_subspace.rs"]
pub mod pcct_subspace;

#[path = "../../../../../../../../src/arch/aarch64/acpi/pcct_types.rs"]
pub mod pcct_types;

#[path = "../../../../../../../../src/arch/aarch64/acpi/sdt.rs"]
pub mod sdt;

#[path = "../../../../../../../../src/arch/aarch64/acpi/spcr_tail.rs"]
pub mod spcr_tail;
