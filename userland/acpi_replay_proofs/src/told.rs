// NONOS Operating System (AGPL-3.0-or-later)
//! capsule_acpi's rule for telling a refused region (host/told.rs), mounted
//! as it is: each (space, region base) once, the first BOUND of them, then
//! one line saying the rest go untold.

#[path = "../../capsule_acpi/src/host/told.rs"]
mod rule;

pub use rule::{tell, Tell, BOUND};
