// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/sdt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/address_space.rs"]
pub mod address_space;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/generic_address.rs"]
pub mod generic_address;

pub use address_space::AddressSpace;
pub use generic_address::GenericAddress;
