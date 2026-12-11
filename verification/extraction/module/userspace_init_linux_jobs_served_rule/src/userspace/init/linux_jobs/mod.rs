// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/userspace/init/linux_jobs/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/userspace/init/linux_jobs/served_rule.rs"]
pub mod served_rule;

#[path = "../../../../../../../../src/userspace/init/linux_jobs/stage.rs"]
pub mod stage;
