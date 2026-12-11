// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/sdt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/entry_count.rs"]
pub mod entry_count;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/header.rs"]
pub mod header;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/span.rs"]
pub mod span;

pub use entry_count::{sdt_entry_count, MAX_TABLE_BYTES};
pub use header::SdtHeader;
pub use span::table_span;
