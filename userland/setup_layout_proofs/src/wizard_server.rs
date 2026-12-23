// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The setup navigation shared with host proofs.

#[path = "../../capsule_setup_wizard/src/server/order.rs"]
pub mod order;
#[path = "../../capsule_setup_wizard/src/server/screen_said.rs"]
pub mod screen_said;
#[cfg(test)]
#[path = "screen_said_tests.rs"]
mod screen_said_tests;
#[path = "../../capsule_setup_wizard/src/server/step.rs"]
pub mod step;

#[cfg(test)]
#[path = "wizard_navigation_tests.rs"]
mod navigation_tests;
