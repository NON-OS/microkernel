// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/entry_count.rs"]
pub mod entry_count;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/span.rs"]
pub mod span;

pub use entry_count::{sdt_entry_count, MAX_TABLE_BYTES};
pub use span::table_span;
