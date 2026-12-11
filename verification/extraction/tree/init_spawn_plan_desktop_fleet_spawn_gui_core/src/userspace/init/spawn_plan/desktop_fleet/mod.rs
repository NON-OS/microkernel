// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/userspace/init/spawn_plan/desktop_fleet/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/userspace/init/spawn_plan/desktop_fleet/spawn_compositor.rs"]
pub mod spawn_compositor;

#[path = "../../../../../../../../../src/userspace/init/spawn_plan/desktop_fleet/spawn_gui_core.rs"]
pub mod spawn_gui_core;

#[path = "../../../../../../../../../src/userspace/init/spawn_plan/desktop_fleet/spawn_input_router.rs"]
pub mod spawn_input_router;
